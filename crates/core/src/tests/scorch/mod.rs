//! Scorch raw-layout and deployed-program tests.
//!
//! Scorch runs as two programs: the router takes the swap and pays out of its vaults, and the core
//! program prices it from one shared oracle and an asset account per token. The tests load both
//! programs from their ProgramData accounts, pick three live pairs at test time, and swap through the
//! router in LiteSVM.

use std::{collections::HashMap, ops::Range, sync::Arc};

use litesvm::LiteSVM;
use serde_json::{Value, json};
use solana_account::Account;
use solana_account_decoder::UiAccountEncoding;
use solana_commitment_config::CommitmentConfig;
use solana_instruction::{AccountMeta, Instruction, error::InstructionError};
use solana_program_pack::Pack;
use solana_pubkey::Pubkey;
use solana_rpc_client_api::{config::RpcAccountInfoConfig, filter::RpcFilterType};
use solana_signature::Signature;
use solana_transaction::Transaction;
use solana_transaction_error::TransactionError;
use spl_token_2022_interface::{
    extension::{BaseStateWithExtensions, StateWithExtensions},
    state::Mint,
};
use surfpool_types::{
    AccountAddress, KeepAliveAddress, KeepAliveClock, OverrideInstance, OverrideTemplate,
    RawEncoding, Scenario,
};

use crate::{
    scenarios::{TemplateRegistry, template_registry},
    surfnet::{GetAccountResult, remote::SurfnetRemoteClient, svm::SurfnetSvm},
    tests::helpers::diff_indices,
    types::RemoteRpcResult,
};

const RPC_URL_ENV: &str = "SURFPOOL_TEST_RPC_URL";
const DEFAULT_RPC_URL: &str = "https://api.mainnet-beta.solana.com";
const ROUTER: Pubkey = Pubkey::from_str_const("SCoRcH8c2dpjvcJD6FiPbCSQyQgu3PcUAWj2Xxx3mqn");
const CORE: Pubkey = Pubkey::from_str_const("ojh19ojaKduoJZuaJADhcVGp4xt1TcdAvZmpVsCorch");
const AUTHORITY: Pubkey = Pubkey::from_str_const("EHcege7dok1iYs7SxL2XzDPvhg6XzMVcx2V5SkMUurJP");
const ORACLE: Pubkey = Pubkey::from_str_const("HLixVmXdBqzP1sXT9au4BHcvUjDgx5ev16cEJdd9tUSM");
const TOKEN: Pubkey = Pubkey::from_str_const("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const TOKEN_2022: Pubkey = Pubkey::from_str_const("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
const MEMO: Pubkey = Pubkey::from_str_const("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");
const TAKER: Pubkey = Pubkey::from_str_const("CsqNfUnwbVbDQRQFUGCRCik8auK1ExfvwTYvM6Zc1uPe");

const ASSET_SIZE: usize = 624;
const PAIR_SIZE: usize = 658;
const ORACLE_SIZE: usize = 4403;
/// The core program indexes oracle entries by a u16 below 96.
const ENTRIES: usize = 96;
const TIME_MASK: u64 = 0x0199_76b9_5796;
const PRICE_KEY: u64 = 0xf661_df23_3baf_d080;
const PUBLICATION: &str = "scorch-oracle-publication";
/// A fee of this value is no fee: a pair with it takes its fee from its two tokens.
const NO_FEE: u32 = u32::MAX;
/// Byte 154 is the side of the pair's first ladder record; 0 means the pair has no ladder.
const PAIR_LADDER: usize = 154;
const STATUS: Range<usize> = 1..2;
const ASSET_SALE_SPREAD: Range<usize> = 89..93;
const AMOUNT: Range<usize> = 64..72;
const REFERENCE_AND_BAND: Range<usize> = 595..615;

const HALTED: u32 = 5459;
const STALE_SLOT: u32 = 5460;
const STALE_TIME: u32 = 5464;
const OUT_OF_BAND: u32 = 5465;
/// Core's pricing met a zero or an overflow.
const BAD_PRICE: u32 = 5895;
/// The bought token has an oracle price of 0.
const NO_PRICE: u32 = 5894;
/// The bought token's vault, or the ladder side the trade fills, cannot cover the output.
const VAULT_SHORT: u32 = 5889;
/// A ladder record with a side of 3 or more.
const MALFORMED: InstructionError = InstructionError::InvalidArgument;

/// The largest trade the tests send; smaller when a ladder's first tier ends earlier.
const TRADE_USD: f64 = 50.0;

fn client() -> SurfnetRemoteClient {
    SurfnetRemoteClient::new(
        std::env::var(RPC_URL_ENV).unwrap_or_else(|_| DEFAULT_RPC_URL.to_string()),
    )
}

async fn fetch(addresses: &[Pubkey]) -> Vec<Account> {
    let client = client();
    let mut out = Vec::new();
    for batch in addresses.chunks(100) {
        let mut errors = Vec::new();
        let results = loop {
            match client
                .get_multiple_accounts(batch, CommitmentConfig::confirmed())
                .await
            {
                Ok(v) => break v,
                Err(e) => {
                    errors.push(e.to_string());
                    assert!(errors.len() < 5, "fetch {batch:?}: {errors:?}");
                    tokio::time::sleep(std::time::Duration::from_millis(750 * errors.len() as u64))
                        .await;
                }
            }
        };
        out.extend(
            results
                .into_iter()
                .zip(batch)
                .map(|(result, address)| match result {
                    GetAccountResult::FoundAccount(_, account, _)
                    | GetAccountResult::FoundCoupledAccount((_, account), _, _) => account,
                    GetAccountResult::None(_) => panic!("{address} no longer exists"),
                }),
        );
    }
    out
}

async fn core_accounts(size: usize) -> Vec<(Pubkey, Account)> {
    let config = RpcAccountInfoConfig {
        encoding: Some(UiAccountEncoding::Base64),
        commitment: Some(CommitmentConfig::confirmed()),
        ..Default::default()
    };
    let filters = Some(vec![RpcFilterType::DataSize(size as u64)]);
    let mut errors = Vec::new();
    let accounts = loop {
        match client()
            .get_program_accounts(&CORE, config.clone(), filters.clone())
            .await
        {
            Ok(RemoteRpcResult::Ok(accounts)) => break accounts,
            Ok(RemoteRpcResult::MethodNotSupported) => panic!("getProgramAccounts not supported"),
            Err(e) => {
                errors.push(e.to_string());
                assert!(errors.len() < 5, "getProgramAccounts: {errors:?}");
                tokio::time::sleep(std::time::Duration::from_millis(1500 * errors.len() as u64))
                    .await;
            }
        }
    };
    accounts
        .into_iter()
        .map(|(key, account)| {
            let data = account.data.decode().expect("base64 account data");
            let account = Account {
                lamports: account.lamports,
                data,
                owner: account.owner.parse().expect("owner"),
                executable: account.executable,
                rent_epoch: account.rent_epoch,
            };
            (key, account)
        })
        .collect()
}

fn word(data: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(data[offset..offset + 8].try_into().unwrap())
}

fn put(data: &mut [u8], offset: usize, value: u64) {
    data[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

fn u16_at(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

fn u32_at(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap())
}

fn pubkey_at(data: &[u8], offset: usize) -> Pubkey {
    Pubkey::new_from_array(data[offset..offset + 32].try_into().unwrap())
}

fn amount(data: &[u8]) -> u64 {
    word(data, 64)
}

/// Where asset `index` starts in the oracle: price word, power of ten, slot, masked time.
fn entry(index: usize) -> usize {
    210 + 32 * index
}

fn index_of(asset: &[u8]) -> usize {
    u16_at(asset, 14) as usize
}

/// The payload offset of the oracle's trailing record of type `kind`: records of
/// `[u8 type][u16 length][payload]` follow the 96 entries.
fn oracle_record(oracle: &[u8], kind: u8) -> Option<usize> {
    let mut at = entry(ENTRIES);
    while at + 3 <= oracle.len() {
        let length = u16_at(oracle, at + 1) as usize;
        if oracle[at] == kind {
            return Some(at + 3);
        }
        at += 3 + length;
    }
    None
}

fn decode_price(stored: u64) -> u64 {
    stored.rotate_right(17) ^ PRICE_KEY
}

fn encode_price(plain: u64) -> u64 {
    (plain ^ PRICE_KEY).rotate_left(17)
}

/// `scorch-oracle-price` takes the price times 2^17: the program rotates the stored word by 17.
const PRICE_UNIT: u64 = 1 << 17;

fn price_key(index: usize) -> String {
    format!("prices.{index}.price")
}

fn price(plain: u64) -> Value {
    json!((plain * PRICE_UNIT).to_string())
}

/// The oracle with asset `index` priced at `plain` by `scorch-oracle-price`.
fn priced(oracle: &[u8], index: usize, plain: u64) -> Vec<u8> {
    apply_raw(
        "scorch-oracle-price",
        oracle,
        &[(&price_key(index), price(plain))],
    )
}

fn published_ms(oracle: &[u8], index: usize) -> u64 {
    word(oracle, entry(index) + 24) ^ TIME_MASK
}

fn set_published_ms(oracle: &mut [u8], index: usize, unix_ms: u64) {
    put(oracle, entry(index) + 24, unix_ms ^ TIME_MASK);
}

/// Every entry carries `slot` and `unix_ms`, as keep-alive writes them.
fn stamped(oracle: &[u8], slot: u64, unix_ms: u64) -> bool {
    (0..ENTRIES).all(|i| word(oracle, entry(i) + 16) == slot && published_ms(oracle, i) == unix_ms)
}

/// A `reference_price`: USD per whole token times 2^80.
fn reference(usd: f64) -> u128 {
    (usd * (1u128 << 80) as f64) as u128
}

/// USD per smallest unit of the token at oracle entry `index`.
fn usd_per_atom(oracle: &[u8], index: usize) -> f64 {
    decode_price(word(oracle, entry(index))) as f64 / word(oracle, entry(index) + 8) as f64 / 1e10
}

#[derive(Clone)]
struct Pair {
    address: Pubkey,
    account: Account,
    assets: [(Pubkey, Account); 2],
    mints: [(Pubkey, Account); 2],
    vaults: [(Pubkey, Account); 2],
}

impl Pair {
    fn label(&self) -> String {
        format!("pair {}", self.address)
    }

    fn has_own_ladder(&self) -> bool {
        self.account.data[PAIR_LADDER] != 0
    }

    /// The number of Token-2022 extensions on the pair's mints; 0 when both are classic SPL.
    fn mint_extensions(&self) -> usize {
        self.mints
            .iter()
            .filter(|(_, mint)| mint.owner == TOKEN_2022)
            .map(|(_, mint)| {
                let mint =
                    StateWithExtensions::<Mint>::unpack(&mint.data).expect("Token-2022 mint");
                mint.get_extension_types().expect("mint extensions").len()
            })
            .sum()
    }

    fn is_classic(&self) -> bool {
        self.mints.iter().all(|(_, mint)| mint.owner == TOKEN)
    }
}

struct Live {
    router_elf: Vec<u8>,
    core_elf: Vec<u8>,
    authority: Account,
    oracle: Account,
    assets: Vec<(Pubkey, Account)>,
    pairs: Vec<(Pubkey, Account)>,
    token_accounts: HashMap<Pubkey, Account>,
    /// The deepest eligible classic SPL pair with its own fee and spread.
    own: Pair,
    /// The deepest eligible classic SPL pair that prices from its asset accounts and shares no token
    /// with `own`.
    shared: Pair,
    /// The deepest eligible pair with a Token-2022 mint, among those whose mints carry the fewest
    /// extensions.
    token_2022: Pair,
}

impl Live {
    fn pairs(&self) -> [&Pair; 3] {
        [&self.own, &self.shared, &self.token_2022]
    }
}

async fn live() -> Arc<Live> {
    static CACHE: tokio::sync::OnceCell<Arc<Live>> = tokio::sync::OnceCell::const_new();
    CACHE
        .get_or_init(|| async {
            let programs = fetch(&[ROUTER, CORE]).await;
            let programdata = fetch(&[
                pubkey_at(&programs[0].data, 4),
                pubkey_at(&programs[1].data, 4),
            ])
            .await;
            let shared_accounts = fetch(&[AUTHORITY, ORACLE]).await;
            let oracle = shared_accounts[1].clone();
            let assets = core_accounts(ASSET_SIZE).await;
            let pairs = core_accounts(PAIR_SIZE).await;
            let keys: Vec<Pubkey> = assets
                .iter()
                .flat_map(|(_, asset)| [pubkey_at(&asset.data, 16), pubkey_at(&asset.data, 48)])
                .collect();
            let token_accounts: HashMap<Pubkey, Account> =
                keys.iter().copied().zip(fetch(&keys).await).collect();

            let newest_ms = assets
                .iter()
                .map(|(_, asset)| published_ms(&oracle.data, index_of(&asset.data)))
                .max()
                .expect("assets");
            let newest_slot = (0..ENTRIES)
                .map(|i| word(&oracle.data, entry(i) + 16))
                .max()
                .unwrap();
            let side = |mint: Pubkey| {
                let (key, asset) = assets
                    .iter()
                    .find(|(_, asset)| pubkey_at(&asset.data, 16) == mint)?;
                let index = index_of(&asset.data);
                let vault = pubkey_at(&asset.data, 48);
                let (mint_account, vault_account) =
                    (&token_accounts[&mint], &token_accounts[&vault]);
                let usable = asset.data[1] & 1 == 1
                    && asset.data[88] == 1
                    && [TOKEN, TOKEN_2022].contains(&mint_account.owner)
                    && amount(&vault_account.data) > 0
                    && decode_price(word(&oracle.data, entry(index))) > 0
                    && newest_ms - published_ms(&oracle.data, index) < 60_000
                    && newest_slot - word(&oracle.data, entry(index) + 16) < 150;
                usable.then(|| {
                    let depth =
                        amount(&vault_account.data) as f64 * usd_per_atom(&oracle.data, index);
                    (
                        (*key, asset.clone()),
                        (mint, mint_account.clone()),
                        (vault, vault_account.clone()),
                        depth,
                    )
                })
            };
            let mut candidates: Vec<((f64, f64), Pair)> = pairs
                .iter()
                .filter(|(_, pair)| pair.data[1] & 1 == 1)
                .filter_map(|(address, pair)| {
                    let a = side(pubkey_at(&pair.data, 16))?;
                    let b = side(pubkey_at(&pair.data, 82))?;
                    Some((
                        (a.3.min(b.3), a.3.max(b.3)),
                        Pair {
                            address: *address,
                            account: pair.clone(),
                            assets: [a.0, b.0],
                            mints: [a.1, b.1],
                            vaults: [a.2, b.2],
                        },
                    ))
                })
                .collect();
            // Pairs of one thin token tie on depth; the deeper other token decides.
            candidates.sort_by(|(a, _), (b, _)| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)));
            let by_depth = || candidates.iter().map(|(_, pair)| pair);
            let own = by_depth()
                .filter(|pair| pair.is_classic())
                .find(|pair| pair.has_own_ladder())
                .cloned()
                .expect("no eligible live candidate: no active pair with its own pricing");
            let shared = by_depth()
                .filter(|pair| pair.is_classic())
                .find(|pair| {
                    !pair.has_own_ladder()
                        && pair
                            .mints
                            .iter()
                            .all(|(mint, _)| own.mints.iter().all(|(other, _)| other != mint))
                })
                .cloned()
                .expect("no eligible live candidate: no active pair that prices from its assets");
            let token_2022 = by_depth()
                .filter(|pair| !pair.is_classic())
                .min_by_key(|pair| pair.mint_extensions())
                .cloned()
                .expect("no eligible live candidate: no active pair with a Token-2022 mint");
            Arc::new(Live {
                router_elf: programdata[0].data[45..].to_vec(),
                core_elf: programdata[1].data[45..].to_vec(),
                authority: shared_accounts[0].clone(),
                oracle,
                assets,
                pairs,
                token_accounts,
                own,
                shared,
                token_2022,
            })
        })
        .await
        .clone()
}

/// The bytes a swap reads, so a test can change them before swapping.
#[derive(Clone)]
struct State {
    oracle: Vec<u8>,
    pair: Vec<u8>,
    assets: [Vec<u8>; 2],
    vaults: [Vec<u8>; 2],
}

impl State {
    /// The pair's upstream bytes, with its two oracle entries stamped as one publication at the
    /// newer entry's slot and time; one snapshot can catch the maker between two entries.
    fn of(live: &Live, pair: &Pair) -> Self {
        let mut state = Self {
            oracle: live.oracle.data.clone(),
            pair: pair.account.data.clone(),
            assets: [pair.assets[0].1.data.clone(), pair.assets[1].1.data.clone()],
            vaults: [pair.vaults[0].1.data.clone(), pair.vaults[1].1.data.clone()],
        };
        let (slot, unix_ms) = state.newest();
        for index in [state.index(0), state.index(1)] {
            put(&mut state.oracle, entry(index) + 16, slot);
            set_published_ms(&mut state.oracle, index, unix_ms);
        }
        state
    }

    fn index(&self, side: usize) -> usize {
        index_of(&self.assets[side])
    }

    /// The newer slot and publication time of the pair's two entries.
    fn newest(&self) -> (u64, u64) {
        let (a, b) = (self.index(0), self.index(1));
        let slot = |i| word(&self.oracle, entry(i) + 16);
        let unix_ms = |i| published_ms(&self.oracle, i);
        (slot(a).max(slot(b)), unix_ms(a).max(unix_ms(b)))
    }

    /// The oracle row nearest the token at `side` that prices neither token of the pair.
    fn neighbor(&self, side: usize) -> usize {
        let index = self.index(side);
        (0..ENTRIES)
            .filter(|i| ![index, self.index(1 - side)].contains(i))
            .min_by_key(|i| i.abs_diff(index))
            .unwrap()
    }

    fn with_oracle(&self, oracle: Vec<u8>) -> Self {
        Self {
            oracle,
            ..self.clone()
        }
    }

    /// USD per whole token at `side`, with the decimals its asset account stores.
    fn usd(&self, side: usize) -> f64 {
        usd_per_atom(&self.oracle, self.index(side)) * 10f64.powi(self.assets[side][615] as i32)
    }

    fn fair_output(&self, input: usize, amount_in: u64) -> f64 {
        amount_in as f64 * usd_per_atom(&self.oracle, self.index(input))
            / usd_per_atom(&self.oracle, self.index(1 - input))
    }

    fn worth(&self, side: usize, usd: f64) -> u64 {
        (usd / usd_per_atom(&self.oracle, self.index(side))) as u64
    }

    /// A quarter of the smallest first-tier size the pair prices from, so a spread applies whole.
    /// The sizes read as USD times 10^10.
    fn trade_usd(&self) -> f64 {
        let first_tier = if self.pair[PAIR_LADDER] == 0 {
            [88, 109]
                .iter()
                .flat_map(|record| {
                    self.assets
                        .iter()
                        .map(move |asset| word(asset, record + 13))
                })
                .min()
        } else {
            [154, 175]
                .iter()
                .map(|record| word(&self.pair, record + 13))
                .min()
        };
        (first_tier.unwrap() as f64 / 4e10).min(TRADE_USD)
    }

    /// The pair's newest entry slot and publication time, which the Clock is set to.
    fn clock(&self) -> (u64, u64) {
        let (slot, unix_ms) = self.newest();
        (slot, unix_ms / 1000 * 1000)
    }
}

/// The taker's account of `vault`'s mint: the same token program and the same extensions after the
/// 165-byte base, as an associated token account of that mint carries.
fn token_account(vault: &Account, amount: u64) -> Account {
    let mut data = vault.data.clone();
    let base = spl_token_interface::state::Account::LEN;
    spl_token_interface::state::Account {
        mint: pubkey_at(&vault.data, 0),
        owner: TAKER,
        amount,
        state: spl_token_interface::state::AccountState::Initialized,
        ..Default::default()
    }
    .pack_into_slice(&mut data[..base]);
    Account {
        data,
        owner: vault.owner,
        ..Account::default()
    }
}

/// The core program checks that bits 4..7 of the first byte match the quote slot modulo 7; a
/// mismatch still fills, about 10 bps worse.
fn quote_id(slot: u64) -> [u8; 16] {
    let slot24 = slot & 0xff_ffff;
    let mut id = [0u8; 16];
    id[0] = 0x80 | (((slot24 % 7) as u8) << 4);
    id[1..4].copy_from_slice(&slot24.to_le_bytes()[..3]);
    id
}

/// Swaps `amount_in` of the pair's token `input` (0 is its first token) through the router and
/// returns what the taker received.
fn swap_at(
    live: &Live,
    pair: &Pair,
    state: &State,
    input: usize,
    amount_in: u64,
    clock: (u64, u64),
) -> Result<u64, TransactionError> {
    swap_into(live, pair, state, input, amount_in, clock).map(|(output, _)| output)
}

/// `swap_at`, also returning the accounts as the swap left them.
fn swap_into(
    live: &Live,
    pair: &Pair,
    state: &State,
    input: usize,
    amount_in: u64,
    (slot, unix_ms): (u64, u64),
) -> Result<(u64, State), TransactionError> {
    let output = 1 - input;
    let mut svm = LiteSVM::new()
        .with_sigverify(false)
        .with_blockhash_check(false);
    svm.add_program(ROUTER, &live.router_elf)
        .expect("router ELF");
    svm.add_program(CORE, &live.core_elf).expect("core ELF");
    let mut clock: solana_clock::Clock = svm.get_sysvar();
    clock.slot = slot;
    clock.unix_timestamp = (unix_ms / 1000) as i64;
    svm.set_sysvar(&clock);

    let mut accounts = vec![
        (AUTHORITY, &live.authority, &live.authority.data),
        (ORACLE, &live.oracle, &state.oracle),
        (pair.address, &pair.account, &state.pair),
    ];
    for side in 0..2 {
        let (asset, vault, mint) = (&pair.assets[side], &pair.vaults[side], &pair.mints[side]);
        accounts.push((asset.0, &asset.1, &state.assets[side]));
        accounts.push((vault.0, &vault.1, &state.vaults[side]));
        accounts.push((mint.0, &mint.1, &mint.1.data));
    }
    for (key, template, data) in accounts {
        let account = Account {
            data: data.clone(),
            ..template.clone()
        };
        svm.set_account(key, account).unwrap();
    }
    let (user_in, user_out) = (Pubkey::new_unique(), Pubkey::new_unique());
    svm.airdrop(&TAKER, 1_000_000_000).unwrap();
    for (key, side, amount) in [(user_in, input, amount_in), (user_out, output, 0)] {
        let mut account = token_account(&pair.vaults[side].1, amount);
        account.lamports = svm.minimum_balance_for_rent_exemption(account.data.len());
        svm.set_account(key, account).unwrap();
    }

    let mut data = vec![2u8];
    data.extend_from_slice(&quote_id(slot));
    data.push(0);
    data.extend_from_slice(&amount_in.to_le_bytes());
    data.extend_from_slice(&0u64.to_le_bytes());
    let swap = Instruction {
        program_id: ROUTER,
        accounts: vec![
            AccountMeta::new_readonly(AUTHORITY, false),
            AccountMeta::new(TAKER, true),
            AccountMeta::new(user_in, false),
            AccountMeta::new(user_out, false),
            AccountMeta::new(pair.vaults[input].0, false),
            AccountMeta::new(pair.vaults[output].0, false),
            AccountMeta::new_readonly(pair.mints[input].0, false),
            AccountMeta::new_readonly(pair.mints[output].0, false),
            AccountMeta::new_readonly(pair.mints[input].1.owner, false),
            AccountMeta::new_readonly(pair.mints[output].1.owner, false),
            AccountMeta::new_readonly(MEMO, false),
            AccountMeta::new_readonly(CORE, false),
            AccountMeta::new_readonly(ORACLE, false),
            AccountMeta::new(pair.assets[0].0, false),
            AccountMeta::new(pair.assets[1].0, false),
            AccountMeta::new(pair.address, false),
            AccountMeta::new_readonly(solana_sdk_ids::sysvar::instructions::ID, false),
        ],
        data,
    };
    let message =
        solana_message::Message::new_with_blockhash(&[swap], Some(&TAKER), &svm.latest_blockhash());
    let tx = Transaction {
        signatures: vec![Signature::default(); message.header.num_required_signatures as usize],
        message,
    };
    svm.send_transaction(tx).map_err(|failed| failed.err)?;
    let read = |key: &Pubkey| svm.get_account(key).unwrap().data;
    let after = State {
        oracle: read(&ORACLE),
        pair: read(&pair.address),
        assets: [read(&pair.assets[0].0), read(&pair.assets[1].0)],
        vaults: [read(&pair.vaults[0].0), read(&pair.vaults[1].0)],
    };
    Ok((amount(&read(&user_out)), after))
}

/// The amount of token `input` the tests sell on `pair`, read from upstream state.
fn trade(live: &Live, pair: &Pair, input: usize) -> u64 {
    let upstream = State::of(live, pair);
    upstream.worth(input, upstream.trade_usd())
}

/// A swap of the test trade at the pair's own Clock.
fn swap(live: &Live, pair: &Pair, state: &State, input: usize) -> Result<u64, TransactionError> {
    swap_at(
        live,
        pair,
        state,
        input,
        trade(live, pair, input),
        state.clock(),
    )
}

fn refused(code: u32) -> Result<u64, TransactionError> {
    Err(TransactionError::InstructionError(
        0,
        InstructionError::Custom(code),
    ))
}

fn fill(result: Result<u64, TransactionError>, context: &str) -> u64 {
    result.unwrap_or_else(|e| panic!("{context}: {e:?}"))
}

fn values(entries: &[(impl AsRef<str>, Value)]) -> HashMap<String, Value> {
    entries
        .iter()
        .map(|(key, value)| (key.as_ref().to_string(), value.clone()))
        .collect()
}

const UNCHANGED: [(&str, Value); 0] = [];
const TIER_FIELDS: [&str; 3] = ["spread", "remaining", "cap"];

fn spreads(fee: u64, sale: u64, purchase: u64) -> [(&'static str, Value); 3] {
    [
        ("fee", json!(fee)),
        ("sale_spread", json!(sale)),
        ("purchase_spread", json!(purchase)),
    ]
}

fn apply_raw(id: &str, data: &[u8], entries: &[(impl AsRef<str>, Value)]) -> Vec<u8> {
    let template = template_registry()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"));
    assert!(template.raw_layout, "{id} must use raw-layout writes");
    template
        .materialize_raw_layout(data, &values(entries), 0)
        .unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// What keep-alive writes to the oracle in `slot` at `unix_time_ms`: every template's shipped
/// import.
fn scorch_keep_alive(oracle: &[u8], slot: u64, unix_time_ms: u64) -> Vec<u8> {
    let registry = template_registry();
    let import = registry
        .get("scorch-asset-spread")
        .and_then(|template| template.keep_alive.first())
        .expect("scorch-asset-spread keeps the oracle current");
    let values = import
        .values_at(&KeepAliveClock { slot, unix_time_ms })
        .expect("keep-alive values");
    registry
        .keep_alive_template(&import.template)
        .expect("keep-alive template")
        .materialize_raw_layout(oracle, &values, slot)
        .unwrap_or_else(|e| panic!("{}: {e}", import.template))
}

/// The slot and the masked time of every entry: what keep-alive writes.
fn publication_words() -> Vec<Range<usize>> {
    (0..ENTRIES).map(|i| entry(i) + 16..entry(i) + 32).collect()
}

// A write can leave a byte equal to the original, so only "nothing outside moved" holds.
fn assert_only_within(before: &[u8], after: &[u8], ranges: &[Range<usize>], context: &str) {
    assert_eq!(before.len(), after.len(), "{context}: length changed");
    for i in diff_indices(before, after) {
        assert!(
            ranges.iter().any(|r| r.contains(&i)),
            "{context}: byte {i} changed outside {ranges:?}"
        );
    }
}

fn assert_ratio(actual: u64, base: u64, expected: f64, context: &str, what: &str) {
    let ratio = actual as f64 / base as f64;
    assert!(
        (ratio - expected).abs() < 2e-4,
        "{context}: {what}: output ratio {ratio:.6}, expected {expected:.6} ({actual} vs {base})"
    );
}

#[tokio::test]
async fn scorch_programs_vaults_and_oracle_match_the_chain() {
    let live = live().await;
    for elf in [&live.router_elf, &live.core_elf] {
        assert!(elf.starts_with(b"\x7fELF"), "ProgramData must hold an ELF");
    }
    assert_eq!(
        Pubkey::find_program_address(&[b"authority"], &ROUTER).0,
        AUTHORITY
    );
    assert_eq!(live.authority.owner, ROUTER);

    let registry = TemplateRegistry::new();
    for template in registry.by_protocol("Scorch") {
        let [import] = template.keep_alive.as_slice() else {
            panic!("{} must import keep-alive", template.id);
        };
        let KeepAliveAddress::Account(AccountAddress::Pubkey(literal)) = &import.address else {
            panic!("{} must keep a fixed oracle alive", template.id);
        };
        assert_eq!(
            literal.parse::<Pubkey>().unwrap(),
            Pubkey::find_program_address(&[b"oracle"], &CORE).0,
            "{}: the oracle literal is the core program's oracle",
            template.id
        );
    }
    assert_eq!(live.oracle.owner, CORE);
    assert_eq!(live.oracle.data.len(), ORACLE_SIZE);

    for (key, asset) in &live.assets {
        let (mint, vault) = (pubkey_at(&asset.data, 16), pubkey_at(&asset.data, 48));
        let vault_account = &live.token_accounts[&vault];
        assert!(
            [TOKEN, TOKEN_2022].contains(&vault_account.owner),
            "asset {key}: vault {vault} is not a token account"
        );
        assert_eq!(
            pubkey_at(&vault_account.data, 0),
            mint,
            "asset {key} vault mint"
        );
        assert_eq!(
            pubkey_at(&vault_account.data, 32),
            AUTHORITY,
            "asset {key}: vault {vault} must belong to the router's authority"
        );
    }
    for (key, pair) in &live.pairs {
        for (mint_at, vault_at) in [(16, 48), (82, 114)] {
            let mint = pubkey_at(&pair.data, mint_at);
            let Some((_, asset)) = live
                .assets
                .iter()
                .find(|(_, asset)| pubkey_at(&asset.data, 16) == mint)
            else {
                continue;
            };
            assert_eq!(
                pubkey_at(&pair.data, vault_at),
                pubkey_at(&asset.data, 48),
                "pair {key} stores its token's vault"
            );
        }
    }
}

/// A live ladder alternates sale and purchase records from record 0 and ends each side with a
/// placeholder tier: spread 500000, no size. Size-impact template `id` writes only the spread,
/// remaining and cap of the record a key names, the first and the last alike.
fn assert_ladder(id: &str, data: &[u8], context: &str) {
    let base = [ASSET_LADDER.start, PAIR_LADDER][(data.len() == PAIR_SIZE) as usize];
    let fields = |d: &[u8], at: usize| (u32_at(d, at + 1), word(d, at + 5), word(d, at + 13));
    let ladder = data[base..base + 24 * RECORD].chunks_exact(RECORD);
    let records: Vec<&[u8]> = ladder.take_while(|record| record[0] != 0).collect();
    for (k, record) in records.iter().enumerate() {
        assert_eq!(record[0] as usize, 1 + k % 2, "{context}: {k}");
    }
    assert_eq!(records.len() % 2, 0, "{context}: ladder sides");
    for tier in records.iter().rev().take(2) {
        assert_eq!(fields(tier, 0), (500_000, 0, 0), "{context}");
    }
    assert_eq!(apply_raw(id, data, &UNCHANGED), data, "{context}");
    for k in [0, 23] {
        let at = base + k * RECORD;
        let sized = apply_raw(id, data, &TIER_FIELDS.map(|f| (tier_key(k, f), json!(11))));
        let record = at + 1..at + RECORD;
        assert_only_within(data, &sized, &[record], context);
        assert_eq!(fields(&sized, at), (11, 11, 11), "{context}: record {k}");
    }
}

/// The size-impact key of `field` in ladder record `k`.
fn tier_key(k: usize, field: &str) -> String {
    format!("ladder.{k}.{field}")
}

/// Every template writes only its own bytes on every live account, and the layouts they write
/// into still carry the markers the offsets were proven on.
#[tokio::test]
async fn scorch_templates_write_only_proven_bytes_on_every_live_account() {
    let live = live().await;
    for (key, asset) in &live.assets {
        let data = &asset.data;
        let context = format!("asset {key}");
        let decimals = live.token_accounts[&pubkey_at(data, 16)].data[44];
        assert_eq!(data[0], 1, "{context} tag");
        assert_ladder("scorch-asset-size-impact", data, &context);
        assert_eq!((data[592], data[615]), (6, decimals), "{context} extension");
        for id in [
            "scorch-asset-spread",
            "scorch-price-band",
            "scorch-asset-status",
        ] {
            assert_eq!(
                apply_raw(id, data, &UNCHANGED),
                *data,
                "{id} must round-trip {context}"
            );
        }
        let spread = apply_raw("scorch-asset-spread", data, &spreads(7, 11, 13));
        assert_only_within(data, &spread, &[2..6, 89..93, 110..114], &context);
        assert_eq!(u32_at(&spread, 2), 7);
        let band = apply_raw(
            "scorch-price-band",
            data,
            &[
                ("reference_price", json!("1208925819614629174706176")),
                ("band", json!(250_000)),
            ],
        );
        assert_only_within(data, &band, &[REFERENCE_AND_BAND], &context);
        let reference = u128::from_le_bytes(band[595..611].try_into().unwrap());
        assert_eq!(reference, 1 << 80);
        assert_eq!(u32_at(&band, 611), 250_000);
        let halted = apply_raw("scorch-asset-status", data, &[("status", json!(0))]);
        assert_only_within(data, &halted, &[STATUS], &context);
        assert_eq!(halted[1], 0);

        let (oracle, index) = (&live.oracle.data, index_of(data));
        let plain = decode_price(word(oracle, entry(index)));
        // A row never priced holds a zero word, which decodes to the key itself, and a zero scale.
        if word(oracle, entry(index) + 8) == 0 {
            continue;
        }
        assert_eq!(
            priced(oracle, index, plain),
            *oracle,
            "{context}: the stored price is its plain value times 2^17, masked"
        );
        let moved = priced(oracle, index, plain + 12_345);
        assert_only_within(oracle, &moved, &[entry(index)..entry(index) + 8], &context);
        assert_eq!(decode_price(word(&moved, entry(index))), plain + 12_345);
        let (scale, decimals) = (word(oracle, entry(index) + 8), data[615] as i32);
        let usd = usd_per_atom(oracle, index) * 10f64.powi(decimals);
        assert_eq!(
            (usd * scale as f64 * 1e10 / 10f64.powi(decimals)).round() as u64,
            plain,
            "{context}: the guidance's conversion gives back the stored price"
        );
        if pubkey_at(data, 16) == spl_token_interface::native_mint::ID {
            assert_eq!((scale, decimals), (10_000, 9), "the guidance's SOL example");
        }
    }
    for (key, pair) in &live.pairs {
        let data = &pair.data;
        let context = format!("pair {key}");
        assert_eq!(data[0], 2, "{context} tag");
        if data[PAIR_LADDER] == 0 {
            assert_eq!(
                u32_at(data, 2),
                NO_FEE,
                "{context}: no ladder and no fee of its own"
            );
        }
        assert_ladder("scorch-pair-size-impact", data, &context);
        for id in ["scorch-pair-spread", "scorch-pair-status"] {
            assert_eq!(
                apply_raw(id, data, &UNCHANGED),
                *data,
                "{id} must round-trip {context}"
            );
        }
        let spread = apply_raw("scorch-pair-spread", data, &spreads(7, 11, 13));
        assert_only_within(data, &spread, &[2..6, 155..159, 176..180], &context);
        let halted = apply_raw("scorch-pair-status", data, &[("status", json!(0))]);
        assert_only_within(data, &halted, &[STATUS], &context);
    }
    for (key, account) in &live.token_accounts {
        if pubkey_at(&account.data, 32) != AUTHORITY {
            continue;
        }
        let changed = apply_raw(
            "scorch-vault-balance",
            &account.data,
            &[("amount", json!(123))],
        );
        assert_only_within(&account.data, &changed, &[AMOUNT], &format!("vault {key}"));
        assert_eq!(amount(&changed), 123);
    }
    let slot = word(&live.oracle.data, entry(0) + 16) + 1_000;
    let unix_ms = 1_795_000_000_123;
    let republished = scorch_keep_alive(&live.oracle.data, slot, unix_ms);
    assert_only_within(
        &live.oracle.data,
        &republished,
        &publication_words(),
        "oracle",
    );
    assert!(stamped(&republished, slot, unix_ms));
}

/// Each asset's oracle entry holds its price and gates every swap of it by slot and by time.
/// `scorch-oracle-price` writes the price of the row its key names.
#[tokio::test]
async fn scorch_oracle_entry_prices_and_gates_every_swap() {
    let live = live().await;
    for pair in live.pairs() {
        for input in 0..2 {
            let output = 1 - input;
            let context = format!("{} input {input}", pair.label());
            let state = State::of(&live, pair);
            let base = fill(swap(&live, pair, &state, input), &context);
            let amount_in = trade(&live, pair, input);
            let rate = base as f64 / state.fair_output(input, amount_in);
            assert!(
                (0.98..=1.0).contains(&rate),
                "{context}: fill at {rate} of fair"
            );

            let ratio = |state: &State, expected: f64, what: &str| {
                let filled = fill(swap(&live, pair, state, input), &context);
                assert_ratio(filled, base, expected, &context, what);
            };
            let plain = |side: usize| decode_price(word(&state.oracle, entry(state.index(side))));
            let reprice = |side: usize, num: u64, den: u64| {
                state.with_oracle(priced(
                    &state.oracle,
                    state.index(side),
                    plain(side) * num / den,
                ))
            };
            ratio(&reprice(input, 1, 2), 0.5, "sold token at half");
            ratio(&reprice(output, 2, 1), 0.5, "bought token at double");

            // A 1% step of either token scales the output by the ratio of the two plain prices.
            // Scorch rounds its output to a step before the fee and spreads, up to 7e-5 of a live
            // fill, so the ratio holds within assert_ratio's 2e-4.
            let step = |side: usize| plain(side) * 101 / 100;
            let up = step(input) as f64 / plain(input) as f64;
            ratio(&reprice(input, 101, 100), up, "sold token 1% up");
            let down = plain(output) as f64 / step(output) as f64;
            ratio(&reprice(output, 101, 100), down, "bought token 1% up");

            // Past the band the move is refused, until the sold token's reference moves with it.
            let doubled = reprice(input, 2, 1);
            let refusal = swap(&live, pair, &doubled, input);
            assert_eq!(refusal, refused(OUT_OF_BAND), "{context}");
            let mut rebanded = doubled;
            for (side, factor) in [(input, 2.0), (output, 1.0)] {
                let value = json!(reference(state.usd(side) * factor).to_string());
                let bytes = &rebanded.assets[side];
                rebanded.assets[side] =
                    apply_raw("scorch-price-band", bytes, &[("reference_price", value)]);
            }
            ratio(&rebanded, 2.0, "band moved");

            // The template writes only its row, through the program's rotation and key. Its
            // offsets and mask are pinned in scorch_every_written_field_is_pinned_to_its_offset.
            let (index, neighbor) = (state.index(input), state.neighbor(input));
            let with_oracle = |oracle| swap(&live, pair, &state.with_oracle(oracle), input);
            assert_eq!(
                with_oracle(priced(&state.oracle, neighbor, step(input))),
                Ok(base),
                "{context}: row {neighbor} prices another token"
            );
            let key = price_key(index);
            let unscaled = [(key.as_str(), json!(step(input)))];
            assert_eq!(
                with_oracle(apply_raw("scorch-oracle-price", &state.oracle, &unscaled)),
                refused(BAD_PRICE),
                "{context}: a value not times 2^17 decodes as {}",
                step(input).rotate_right(17)
            );
            assert_eq!(
                with_oracle(priced(&state.oracle, index, 0)),
                Ok(0),
                "{context}: a sold token priced at 0 pays nothing"
            );
            assert_eq!(
                with_oracle(priced(&state.oracle, state.index(output), 0)),
                refused(NO_PRICE),
                "{context}: a bought token priced at 0"
            );

            // An entry is refused once its age times the oracle's slot factor exceeds the limit at
            // byte 10 of the token's and the pair's accounts.
            let (slot, unix_ms) = state.clock();
            let aged = |state: &State, age: u64| {
                let mut aged = state.clone();
                put(&mut aged.oracle, entry(index) + 16, slot - age);
                swap_at(&live, pair, &aged, input, amount_in, (slot, unix_ms))
            };
            let factor = oracle_record(&state.oracle, 5).expect("slot factor record");
            assert_eq!(u32_at(&state.oracle, factor), 200, "{context}: slot factor");
            let mut longer = state.clone();
            for bytes in [&mut longer.assets[input], &mut longer.pair] {
                bytes[10..14].copy_from_slice(&1_000u32.to_le_bytes());
            }
            let mut faster = state.clone();
            faster.oracle[factor..factor + 4].copy_from_slice(&100u32.to_le_bytes());
            for (limits, what, age, expected) in [
                (&state, "shipped", 3, Ok(base)),
                (&state, "shipped", 4, refused(STALE_SLOT)),
                (&longer, "limit 1000", 5, Ok(base)),
                (&longer, "limit 1000", 6, refused(STALE_SLOT)),
                (&faster, "factor 100", 6, Ok(base)),
                (&faster, "factor 100", 7, refused(STALE_SLOT)),
            ] {
                assert_eq!(aged(limits, age), expected, "{context}: {what}, age {age}");
            }
            for (shift, fills) in [
                (-3_000i64, true),
                (-3_001, false),
                (3_000, true),
                (3_001, false),
            ] {
                let mut aged = state.clone();
                set_published_ms(&mut aged.oracle, state.index(output), unix_ms);
                set_published_ms(&mut aged.oracle, index, (unix_ms as i64 + shift) as u64);
                let result = swap_at(&live, pair, &aged, input, amount_in, (slot, unix_ms));
                let expected = if fills { Ok(base) } else { refused(STALE_TIME) };
                assert_eq!(
                    result, expected,
                    "{context}: published {shift} ms from the Clock"
                );
            }
        }
    }
}

/// Keep-alive republishes the slot and the time of every entry, so a pair overridden long ago fills
/// exactly as at publication. Stamping the slot alone leaves the time stale.
#[tokio::test]
async fn scorch_keep_alive_republishes_every_entry() {
    let live = live().await;
    let template = template_registry()
        .keep_alive_template(PUBLICATION)
        .expect("keep-alive template");
    for pair in live.pairs() {
        let context = pair.label();
        let state = State::of(&live, pair);
        let base = swap(&live, pair, &state, 0).expect("baseline fill");
        let amount_in = trade(&live, pair, 0);
        let (slot, unix_ms) = state.clock();
        let later = (slot + 1_000, unix_ms + 400_000);
        let at_later =
            |oracle| swap_at(&live, pair, &state.with_oracle(oracle), 0, amount_in, later);

        assert_eq!(
            at_later(state.oracle.clone()),
            refused(STALE_TIME),
            "{context}: nothing republished the entries"
        );
        assert_eq!(
            at_later(scorch_keep_alive(&state.oracle, later.0, later.1)),
            Ok(base),
            "{context}: keep-alive must restore the exact fill"
        );
        for (field, value, expected) in [
            ("slot", later.0, refused(STALE_TIME)),
            ("publication_time_ms", later.1, refused(STALE_SLOT)),
        ] {
            let stamp = template
                .materialize_raw_layout(&state.oracle, &values(&[(field, json!(value))]), later.0)
                .expect("stamp");
            assert_eq!(
                at_later(stamp),
                expected,
                "{context}: a {field} stamp alone leaves the other field stale"
            );
        }
    }
}

#[tokio::test]
async fn scorch_asset_spread_prices_pairs_without_their_own_pricing() {
    let live = live().await;
    for pair in [&live.shared, &live.token_2022] {
        for input in 0..2 {
            let output = 1 - input;
            let context = format!("{} input {input}", pair.label());
            let mut zero = State::of(&live, pair);
            for side in 0..2 {
                zero.assets[side] =
                    apply_raw("scorch-asset-spread", &zero.assets[side], &spreads(0, 0, 0));
            }
            let base = fill(swap(&live, pair, &zero, input), &context);
            let with = |side: usize, property: &str| {
                let mut state = zero.clone();
                let entries = [(property, json!(10_000))];
                state.assets[side] =
                    apply_raw("scorch-asset-spread", &state.assets[side], &entries);
                fill(swap(&live, pair, &state, input), &context)
            };
            for (side, property, expected) in [
                (input, "fee", 0.99),
                (output, "fee", 0.99),
                (input, "sale_spread", 1.0 / 1.01),
                (output, "purchase_spread", 1.0 / 1.01),
            ] {
                let what = format!("token {side} {property}");
                assert_ratio(with(side, property), base, expected, &context, &what);
            }
            assert_eq!(
                with(input, "purchase_spread"),
                base,
                "{context}: sold token's purchase side"
            );
            assert_eq!(
                with(output, "sale_spread"),
                base,
                "{context}: bought token's sale side"
            );
        }
    }

    let own = &live.own;
    let mut widened = State::of(&live, own);
    let base = swap(&live, own, &widened, 0).expect("baseline fill");
    let wide = spreads(10_000, 10_000, 10_000);
    for side in 0..2 {
        widened.assets[side] = apply_raw("scorch-asset-spread", &widened.assets[side], &wide);
    }
    assert_eq!(
        swap(&live, own, &widened, 0),
        Ok(base),
        "a pair with its own pricing ignores its assets' spreads"
    );
}

#[tokio::test]
async fn scorch_pair_spread_prices_pairs_with_their_own_pricing() {
    let live = live().await;
    let pair = &live.own;
    let mut zero = State::of(&live, pair);
    zero.pair = apply_raw("scorch-pair-spread", &zero.pair, &spreads(0, 0, 0));
    for input in 0..2 {
        let context = format!("{} input {input}", pair.label());
        let base = fill(swap(&live, pair, &zero, input), &context);
        let with = |property: &str| {
            let mut state = zero.clone();
            let entries = [(property, json!(10_000))];
            state.pair = apply_raw("scorch-pair-spread", &state.pair, &entries);
            fill(swap(&live, pair, &state, input), &context)
        };
        let (applies, ignored) = if input == 0 {
            ("sale_spread", "purchase_spread")
        } else {
            ("purchase_spread", "sale_spread")
        };
        assert_ratio(with("fee"), base, 0.99, &context, "fee");
        assert_ratio(with(applies), base, 1.0 / 1.01, &context, applies);
        assert_eq!(
            with(ignored),
            base,
            "{context}: {ignored} prices the other direction"
        );
    }

    // On a pair without a ladder the pair fee still replaces its tokens' fees, and the pair spreads
    // land in an empty record that prices nothing.
    let pair = &live.shared;
    let mut zero = State::of(&live, pair);
    let (no_fee, fee) = ([("fee", json!(0))], [("fee", json!(10_000))]);
    for side in 0..2 {
        zero.assets[side] = apply_raw("scorch-asset-spread", &zero.assets[side], &no_fee);
    }
    let context = pair.label();
    let base = fill(swap(&live, pair, &zero, 0), &context);
    let with = |state: &State, entries: &[(&str, Value)]| {
        let mut state = state.clone();
        state.pair = apply_raw("scorch-pair-spread", &state.pair, entries);
        fill(swap(&live, pair, &state, 0), &context)
    };
    assert_ratio(with(&zero, &fee), base, 0.99, &context, "pair fee");
    let mut costly = zero.clone();
    costly.assets[0] = apply_raw("scorch-asset-spread", &costly.assets[0], &fee);
    assert_eq!(
        with(&costly, &no_fee),
        base,
        "{context}: a pair fee replaces its tokens' fees"
    );
    let both_spreads = [
        ("sale_spread", json!(10_000)),
        ("purchase_spread", json!(10_000)),
    ];
    assert_eq!(
        with(&zero, &both_spreads),
        base,
        "{context}: pair spreads price nothing without a ladder"
    );
}

/// Scorch compares the fill price of the pair's first token, in the second, with the ratio of the
/// two reference prices: a sale above 1 + band times that ratio and a purchase below 1 - band times
/// it are refused. The opposite direction keeps filling.
#[tokio::test]
async fn scorch_price_band_refuses_fills_outside_it() {
    let live = live().await;
    for pair in live.pairs() {
        let state = State::of(&live, pair);
        // References that put the first token's price at `ratio` times their ratio.
        let banded = |ratio: f64| {
            let mut moved = state.clone();
            for (side, usd) in [(0, state.usd(0) / ratio), (1, state.usd(1))] {
                let entries = [
                    ("reference_price", json!(reference(usd).to_string())),
                    ("band", json!(300_000)),
                ];
                moved.assets[side] = apply_raw("scorch-price-band", &moved.assets[side], &entries);
            }
            moved
        };
        for (input, inside, outside) in [(0, 1.29, 1.31), (1, 0.71, 0.69)] {
            let context = format!("{} input {input}", pair.label());
            let base = fill(swap(&live, pair, &state, input), &context);
            let inside_band = swap(&live, pair, &banded(inside), input);
            assert_eq!(inside_band, Ok(base), "{context} at {inside}");
            let outside = banded(outside);
            let refusal = swap(&live, pair, &outside, input);
            assert_eq!(refusal, refused(OUT_OF_BAND), "{context} outside the band");
            assert!(
                swap(&live, pair, &outside, 1 - input).is_ok(),
                "{context}: the opposite direction still fills"
            );
        }
    }
}

#[tokio::test]
async fn scorch_status_halts_a_token_or_one_pair() {
    let live = live().await;
    for pair in live.pairs() {
        let state = State::of(&live, pair);
        for input in 0..2 {
            let context = format!("{} input {input}", pair.label());
            let base = fill(swap(&live, pair, &state, input), &context);
            // Only bit 0 decides: 2 halts and 3 trades, on either token and on the pair.
            for (status, expected) in [(0, refused(HALTED)), (2, refused(HALTED)), (3, Ok(base))] {
                let status = [("status", json!(status))];
                for side in 0..2 {
                    let mut changed = state.clone();
                    changed.assets[side] =
                        apply_raw("scorch-asset-status", &changed.assets[side], &status);
                    assert_eq!(
                        swap(&live, pair, &changed, input),
                        expected,
                        "{context}: token {side} status {status:?}"
                    );
                }
                let mut changed = state.clone();
                changed.pair = apply_raw("scorch-pair-status", &changed.pair, &status);
                assert_eq!(
                    swap(&live, pair, &changed, input),
                    expected,
                    "{context}: pair status {status:?}"
                );
            }
        }
    }
}

/// The bought token's vault must hold the output before Scorch's fee; the sold token's vault only
/// receives, and inventory does not move the price.
#[tokio::test]
async fn scorch_vault_balance_caps_what_a_swap_can_pay() {
    let live = live().await;
    for pair in live.pairs() {
        for input in 0..2 {
            let output = 1 - input;
            let context = format!("{} input {input}", pair.label());
            let state = State::of(&live, pair);
            let base = fill(swap(&live, pair, &state, input), &context);
            let with_vault = |side: usize, balance: u64| {
                let mut changed = state.clone();
                let entries = [("amount", json!(balance))];
                changed.vaults[side] =
                    apply_raw("scorch-vault-balance", &changed.vaults[side], &entries);
                swap(&live, pair, &changed, input)
            };
            assert_eq!(
                with_vault(output, base),
                refused(VAULT_SHORT),
                "{context}: the vault must also cover the fee"
            );
            assert_eq!(
                with_vault(output, base + base / 100),
                Ok(base),
                "{context}: a thin vault that can pay fills at the same rate"
            );
            assert_eq!(
                with_vault(input, 0),
                Ok(base),
                "{context}: sold token's vault"
            );
        }
    }
}

/// The asset, vault and oracle templates materialize through the Surfnet scenario path. Keep-alive
/// stamps the oracle with the surfnet's own slot and Clock time in every later slot and leaves the
/// written prices as they are, and the swap at that Clock prices what was written. An override that
/// fetches the oracle from upstream puts every row back, so one that builds on an earlier price must
/// not fetch.
#[tokio::test]
async fn scorch_scenario_materializes_through_surfnet() {
    let live = live().await;
    let pair = &live.shared;
    let state = State::of(&live, pair);
    let (asset, vault) = (&pair.assets[0], &pair.vaults[1]);
    let (index, neighbor) = (state.index(0), state.neighbor(0));
    let plain = decode_price(word(&live.oracle.data, entry(index)));
    let (moved, beside) = (plain * 101 / 100, 1_000_000);
    let payout = amount(&vault.1.data) / 2;
    let start = state.clock().0 + 500;
    let (mut svm, _simnet_events_rx, _geyser_events_rx) = SurfnetSvm::default();
    svm.set_latest_absolute_slot(start);
    for (key, account) in [
        (ORACLE, &live.oracle),
        (asset.0, &asset.1),
        (vault.0, &vault.1),
    ] {
        svm.inner
            .set_account(key, account.clone())
            .expect("seed account");
    }
    let mut scenario = Scenario::new(
        "Scorch".to_string(),
        "Widen a sale, halve a vault, and move a price".to_string(),
    );
    let instance = |id: &str, slot: u64, key: Pubkey, entries: &[(&str, Value)]| {
        let address = AccountAddress::Pubkey(key.to_string());
        OverrideInstance::new(id.to_string(), slot, address).with_values(values(entries))
    };
    let (spread, halved) = (
        [("sale_spread", json!(10_000))],
        [("amount", json!(payout))],
    );
    scenario.add_override(instance("scorch-asset-spread", 0, asset.0, &spread));
    scenario.add_override(instance("scorch-vault-balance", 0, vault.0, &halved));
    // The prices start one slot later, so the first slot shows keep-alive alone on the oracle.
    for (slot, row, value, fetch) in [
        (1, index, moved, true),
        (3, neighbor, beside, false),
        (7, neighbor, beside, true),
    ] {
        let key = price_key(row);
        let mut write = instance("scorch-oracle-price", slot, ORACLE, &[(&key, price(value))]);
        write.fetch_before_use = fetch;
        scenario.add_override(write);
    }
    svm.register_scenario(scenario, Some(start))
        .expect("register the scenario");
    let remote = Some((client(), CommitmentConfig::confirmed()));
    let read = |svm: &SurfnetSvm, key: &Pubkey| svm.inner.get_account(key).unwrap().unwrap().data;

    svm.materialize_overrides_for_slot(&remote, start)
        .await
        .expect("materialize the scenario");
    let (asset_data, vault_data) = (read(&svm, &asset.0), read(&svm, &vault.0));
    assert_only_within(&asset.1.data, &asset_data, &[ASSET_SALE_SPREAD], "asset");
    assert_eq!(u32_at(&asset_data, 89), 10_000);
    assert_only_within(&vault.1.data, &vault_data, &[AMOUNT], "vault");
    assert_eq!(amount(&vault_data), payout);
    let oracle = read(&svm, &ORACLE);
    assert_only_within(&live.oracle.data, &oracle, &publication_words(), "oracle");
    assert!(
        stamped(&oracle, start, svm.updated_at),
        "keep-alive stamps every entry"
    );

    let now = start + 6;
    for slot in start + 1..=now {
        svm.set_latest_absolute_slot(slot);
        svm.materialize_overrides_for_slot(&remote, slot)
            .await
            .expect("materialize the scenario");
    }
    let (oracle, unix_ms) = (read(&svm, &ORACLE), svm.updated_at);
    assert_eq!(decode_price(word(&oracle, entry(index))), moved);
    assert_eq!(decode_price(word(&oracle, entry(neighbor))), beside);
    assert!(
        stamped(&oracle, now, unix_ms),
        "keep-alive restamps every entry"
    );

    let amount_in = trade(&live, pair, 0);
    let at_now = |state: &State| swap_at(&live, pair, state, 0, amount_in, (now, unix_ms));
    let mut stored = state.with_oracle(oracle.clone());
    put(&mut stored.oracle, entry(index), encode_price(plain));
    let base = at_now(&stored).expect("the republished oracle fills");
    let priced = at_now(&state.with_oracle(oracle)).expect("the overridden price fills");
    assert_ratio(
        priced,
        base,
        moved as f64 / plain as f64,
        "surfnet",
        "price",
    );
    let widened = State {
        assets: [asset_data, state.assets[1].clone()],
        vaults: [state.vaults[0].clone(), vault_data],
        ..stored
    };
    let widened = at_now(&widened).expect("the materialized asset and vault fill");
    let stored_spread = u32_at(&asset.1.data, 89) as f64 / 1e6;
    assert_ratio(
        widened,
        base,
        (1.0 + stored_spread) / 1.01,
        "surfnet",
        "sale spread",
    );

    svm.set_latest_absolute_slot(now + 1);
    svm.materialize_overrides_for_slot(&remote, now + 1)
        .await
        .expect("materialize the refetch");
    let refetched = read(&svm, &ORACLE);
    assert_ne!(
        decode_price(word(&refetched, entry(index))),
        moved,
        "a fetch puts the earlier price back"
    );
    assert_eq!(decode_price(word(&refetched, entry(neighbor))), beside);
    assert!(stamped(&refetched, now + 1, svm.updated_at));
}

/// Every mask the shipped templates write, and the price key, sit in the deployed core program as
/// `lddw` immediates, so a redeploy that changes one fails here.
#[tokio::test]
async fn scorch_masks_match_the_deployed_core_program() {
    let live = live().await;
    let elf = &live.core_elf;
    let lddw_at = |at: usize, value: u64| {
        elf[at] == 0x18
            && elf[at + 4..at + 8] == (value as u32).to_le_bytes()
            && elf[at + 8] == 0
            && elf[at + 12..at + 16] == ((value >> 32) as u32).to_le_bytes()
    };
    let holds_lddw = |value: u64| (0..elf.len() - 16).any(|at| lddw_at(at, value));
    let registry = template_registry();
    let templates = registry
        .by_protocol("Scorch")
        .into_iter()
        .chain(registry.keep_alive_template(PUBLICATION));
    let mut masks = Vec::new();
    for template in templates {
        for property in &template.properties {
            if let Some(
                RawEncoding::U64Xor { mask }
                | RawEncoding::I64Xor { mask }
                | RawEncoding::U64XorStrided { mask, .. }
                | RawEncoding::SlotXor { mask, .. },
            ) = property.encoding
            {
                masks.push((format!("{}:{}", template.id, property.path), mask));
            }
        }
    }
    assert_eq!(
        masks.len(),
        2,
        "the publication time and the price are the masked fields: {masks:?}"
    );
    // Core decodes a price as (word >> 17 | word << 47) ^ key: the two shifts sit just before the
    // key's lddw. A word stored as (plain << 17) ^ rotl(key, 17) decodes to any plain below 2^47.
    let shift_at = |at: usize| {
        (
            elf[at],
            i32::from_le_bytes(elf[at + 4..at + 8].try_into().unwrap()),
        )
    };
    let rotates_by_17 = (24..elf.len() - 16).any(|at| {
        let before: Vec<_> = (1..=3).map(|k| shift_at(at - 8 * k)).collect();
        lddw_at(at, PRICE_KEY) && before.contains(&(0x77, 17)) && before.contains(&(0x67, 47))
    });
    assert!(rotates_by_17, "core must rotate the price word right by 17");
    assert!(
        masks.contains(&(
            "scorch-oracle-price:prices.0.price".to_string(),
            PRICE_KEY.rotate_left(17)
        )),
        "the price template masks with the key rotated left by 17: {masks:?}"
    );
    masks.push(("price key".to_string(), PRICE_KEY));
    for (field, mask) in masks {
        assert!(
            holds_lddw(mask),
            "{field}: {mask:#x} is not an lddw immediate in core"
        );
    }

    // A rotated or misread price word decodes far above any real price.
    for (key, asset) in &live.assets {
        if asset.data[1] & 1 == 0 {
            continue;
        }
        let plain = decode_price(word(&live.oracle.data, entry(index_of(&asset.data))));
        assert!(
            plain < 1 << 47,
            "asset {key}: price {plain} decodes out of range"
        );
    }
}

/// Template `id` reduced to `path`, moved by `delta` bytes, its encoding replaced when given.
fn variant(id: &str, path: &str, delta: isize, encoding: Option<RawEncoding>) -> OverrideTemplate {
    let registry = template_registry();
    let mut template = registry
        .get(id)
        .or_else(|| registry.keep_alive_template(id))
        .cloned()
        .unwrap_or_else(|| panic!("missing {id}"));
    template.properties.retain(|property| property.path == path);
    let property = template
        .properties
        .first_mut()
        .unwrap_or_else(|| panic!("{id} has no {path}"));
    property.offset = Some((property.offset.unwrap() as isize + delta) as usize);
    if let Some(encoding) = encoding {
        property.encoding = Some(encoding);
    }
    template
}

/// A value one template writes, and the swap that reads it: the test trade of token `input` on
/// `pair`, from `state`. A `wrong` encoding, when given, must also change that swap.
struct Field<'a> {
    id: &'static str,
    path: &'static str,
    value: Value,
    pair: &'a Pair,
    state: State,
    input: usize,
    wrong: Option<RawEncoding>,
}

impl<'a> Field<'a> {
    fn on(self, live: &Live, pair: &'a Pair, input: usize) -> Self {
        let state = State::of(live, pair);
        Self {
            pair,
            state,
            input,
            ..self
        }
    }

    fn with_state(self, state: State) -> Self {
        Self { state, ..self }
    }

    fn wrong(self, encoding: RawEncoding) -> Self {
        Self {
            wrong: Some(encoding),
            ..self
        }
    }
}

/// Every field a template or keep-alive writes, moved one byte either way, written too narrow, or
/// with one mask bit flipped, changes the swap's result. Low mask bits move the time by
/// milliseconds, which no fill can see; the mask test above pins them to the program.
#[tokio::test]
async fn scorch_every_written_field_is_pinned_to_its_offset() {
    let live = live().await;
    let (own, shared) = (&live.own, &live.shared);
    // A set low byte makes a one-byte shift visible in the record length below the field.
    let marked = |usd: f64| json!((reference(usd) | 0x55).to_string());
    // Sales of the first token sit at 1.2 times the reference ratio, inside a 30% band.
    let banded = {
        let mut state = State::of(&live, shared);
        for (side, ratio) in [(0, 1.2), (1, 1.0)] {
            let entries = [("reference_price", marked(state.usd(side) / ratio))];
            state.assets[side] = apply_raw("scorch-price-band", &state.assets[side], &entries);
        }
        state
    };
    let later = |pair: &Pair| {
        let (slot, unix_ms) = State::of(&live, pair).clock();
        (slot + 1_000, unix_ms + 400_000)
    };
    let time_mask_flipped = RawEncoding::U64XorStrided {
        count: ENTRIES,
        stride: 32,
        mask: TIME_MASK ^ (1 << 13),
    };
    let price_mask_flipped = RawEncoding::U64Xor {
        mask: PRICE_KEY.rotate_left(17) ^ (1 << 40),
    };
    let field = |id, path, value| Field {
        id,
        path,
        value,
        pair: shared,
        state: State::of(&live, shared),
        input: 0,
        wrong: None,
    };
    let outside = marked(banded.usd(0) / 1.31);
    let deep = json!((1u64 << 56) + 12_345);
    // Sale tier 2 at 10%, so a size that pushes part of the test trade past tier 1 shows.
    let (mut tiered, mut tiered_asset) = (State::of(&live, own), State::of(&live, shared));
    let wide = [(tier_key(2, "spread"), json!(100_000))];
    tiered.pair = apply_raw("scorch-pair-size-impact", &tiered.pair, &wide);
    tiered_asset.assets[0] = apply_raw("scorch-asset-size-impact", &tiered_asset.assets[0], &wide);
    let five = || json!(50_000_000_000u64);
    let mut cases = vec![
        field("scorch-asset-spread", "fee", json!(10_000)),
        field("scorch-asset-spread", "sale_spread", json!(10_000)),
        field("scorch-asset-spread", "purchase_spread", json!(10_000)),
        field("scorch-price-band", "reference_price", outside).with_state(banded.clone()),
        field("scorch-price-band", "band", json!(100_000)).with_state(banded.clone()),
        field("scorch-asset-status", "status", json!(0)),
        field("scorch-pair-spread", "fee", json!(10_000)).wrong(RawEncoding::U16),
        field("scorch-pair-spread", "sale_spread", json!(10_000)).on(&live, own, 0),
        field("scorch-pair-spread", "purchase_spread", json!(10_000)).on(&live, own, 1),
        field("scorch-pair-status", "status", json!(0)).on(&live, own, 0),
        field("scorch-vault-balance", "amount", deep),
        field("scorch-asset-size-impact", "ladder.0.spread", json!(10_000)),
        field("scorch-asset-size-impact", "ladder.0.remaining", five())
            .with_state(tiered_asset.clone()),
        field("scorch-asset-size-impact", "ladder.0.cap", five()).with_state(tiered_asset),
        field("scorch-pair-size-impact", "ladder.0.spread", json!(10_000)).on(&live, own, 1),
        field("scorch-pair-size-impact", "ladder.0.remaining", five())
            .on(&live, own, 0)
            .with_state(tiered.clone()),
        field("scorch-pair-size-impact", "ladder.0.cap", five())
            .on(&live, own, 0)
            .with_state(tiered),
        field(PUBLICATION, "slot", json!(later(own).0)).on(&live, own, 0),
        field(PUBLICATION, "publication_time_ms", json!(later(own).1))
            .on(&live, own, 0)
            .wrong(time_mask_flipped),
    ];
    // The sold token's price 1% up, written under its own row.
    for pair in live.pairs() {
        for input in 0..2 {
            let state = State::of(&live, pair);
            let step = decode_price(word(&state.oracle, entry(state.index(input)))) * 101 / 100;
            let case = field("scorch-oracle-price", "prices.0.price", price(step));
            let case = case.on(&live, pair, input);
            cases.push(case.wrong(price_mask_flipped.clone()));
        }
    }
    for Field {
        id,
        path,
        value,
        pair,
        state,
        input,
        wrong,
    } in cases
    {
        let context = format!("{id}:{path} on {} input {input}", pair.label());
        let key = match path {
            "prices.0.price" => price_key(state.index(input)),
            // The first tier of the side the trade fills: record 0 sells, record 1 buys.
            _ => path.replace(".0.", &format!(".{input}.")),
        };
        let run = |template: &OverrideTemplate| {
            let mut state = state.clone();
            let bytes = match id {
                // A purchase spread prices the bought token.
                "scorch-asset-spread" if path == "purchase_spread" => &mut state.assets[1 - input],
                "scorch-price-band" => &mut state.assets[input],
                asset if asset.starts_with("scorch-asset") => &mut state.assets[input],
                pair if pair.starts_with("scorch-pair") => &mut state.pair,
                "scorch-vault-balance" => &mut state.vaults[1 - input],
                _ => &mut state.oracle,
            };
            if id == PUBLICATION {
                let (other, stamp) = if path == "slot" {
                    ("publication_time_ms", later(pair).1)
                } else {
                    ("slot", later(pair).0)
                };
                *bytes = variant(id, other, 0, None)
                    .materialize_raw_layout(bytes, &values(&[(other, json!(stamp))]), 0)
                    .unwrap_or_else(|e| panic!("{context}: {e}"));
            }
            *bytes = template
                .materialize_raw_layout(bytes, &values(&[(&key, value.clone())]), 0)
                .unwrap_or_else(|e| panic!("{context}: {e}"));
            let clock = if id == PUBLICATION {
                later(pair)
            } else {
                state.clock()
            };
            swap_at(&live, pair, &state, input, trade(&live, pair, input), clock)
        };
        let shipped = run(&variant(id, path, 0, None));
        let mut variants = vec![("one byte lower".to_string(), variant(id, path, -1, None))];
        // A slot written one byte higher reads as a far-future slot, which Scorch accepts as fresh.
        if path != "slot" {
            variants.push(("one byte higher".to_string(), variant(id, path, 1, None)));
        }
        if let Some(encoding) = wrong {
            variants.push((
                format!("as {encoding:?}"),
                variant(id, path, 0, Some(encoding)),
            ));
        }
        for (what, template) in variants {
            assert_ne!(
                run(&template),
                shipped,
                "{context} {what} gives the same swap"
            );
        }
    }

    // The reference is 16 bytes wide: bit 96, past a u64 at 599, lifts it out of the band.
    let purchase = swap(&live, shared, &banded, 1).expect("a purchase inside the band fills");
    let mut lifted = banded.clone();
    lifted.assets[0][607] |= 1;
    assert_ne!(purchase, 0);
    assert_eq!(
        swap(&live, shared, &lifted, 1),
        refused(OUT_OF_BAND),
        "reference bit 96 must count"
    );
}

/// The oracle's u64 at byte 194: ladder sizes are USD times 10^10 times it.
const SIZE_UNIT: usize = 194;
/// `[side u8: 1 sale, 2 purchase, 0 ends][spread u32][remaining u64][cap u64]`, up to 24.
const RECORD: usize = 21;
const ASSET_LADDER: Range<usize> = 88..592;
/// A sale on a pair without its own ladder pays 10^-10 USD units: price 10^6 at scale 10^6.
const USD: (u64, u64, u64) = (1_000_000, 1_000_000, u64::MAX);

/// The ladders a trade of token `input` fills, with the side it takes: the pair's own, or the
/// sold token's sale records and then the bought token's purchase records.
fn legs(state: &mut State, input: usize) -> Vec<(&mut [u8], u8)> {
    let (pair, [first, second]) = (&mut state.pair, &mut state.assets);
    if pair[PAIR_LADDER] != 0 {
        return vec![(&mut pair[PAIR_LADDER..], input as u8 + 1)];
    }
    let mut assets = [first, second];
    assets.rotate_left(input);
    let [sold, bought] = assets;
    vec![(&mut sold[ASSET_LADDER], 1), (&mut bought[ASSET_LADDER], 2)]
}

/// Fills `value` from the `side` records in record order, paying a token of oracle `price` per
/// `scale` out of `vault`. A record takes the smallest of what is left, its remaining size, its
/// cap and what the vault can pay, prices that slice at `price × (1 + spread)` rounded up, and
/// keeps its remaining size minus the slice.
fn fill_side(
    ladder: &mut [u8],
    (side, value, unit): (u8, u64, u64),
    (price, scale, mut vault): (u64, u64, u64),
) -> Result<u64, TransactionError> {
    let (mut left, mut output) = (value, 0);
    for record in ladder.chunks_exact_mut(RECORD) {
        match record[0] {
            _ if left == 0 => break,
            0 => break,
            3.. => return Err(TransactionError::InstructionError(0, MALFORMED)),
            found if found != side => continue,
            _ => {}
        }
        let price = price as u128 + (price as u128 * u32_at(record, 1) as u128).div_ceil(1_000_000);
        let payable = (vault as u128).div_ceil(scale as u128) * price * unit as u128;
        let sizes = word(record, 5).min(word(record, 13));
        let slice = left.min(sizes).min(payable.min(u64::MAX as u128) as u64);
        let paid = ((slice / unit) as u128 / price * scale as u128).min(vault as u128) as u64;
        put(record, 5, word(record, 5) - slice);
        (left, output, vault) = (left - slice, output + paid, vault - paid);
    }
    match left {
        0 => Ok(output),
        _ => refused(VAULT_SHORT),
    }
}

/// Scorch's exact-in output for `amount_in` of token `input`, and the state the swap leaves. The
/// value filled is the sold token's oracle price times the whole multiples of its scale sold.
fn quote(state: &State, input: usize, amount_in: u64) -> Result<(u64, State), TransactionError> {
    let (mut after, unit) = (state.clone(), word(&state.oracle, SIZE_UNIT));
    let row = |side: usize| entry(state.index(side));
    let [price, scale] = [0, 8].map(|at| word(&state.oracle, row(input) + at));
    let value = decode_price(price) * (amount_in / scale) * unit;
    let [price, scale] = [0, 8].map(|at| word(&state.oracle, row(1 - input) + at));
    let bought = (decode_price(price), scale, amount(&state.vaults[1 - input]));
    let output = match &mut legs(&mut after, input)[..] {
        [(ladder, side)] => fill_side(ladder, (*side, value, unit), bought)?,
        [(sold, sale), (paid, purchase)] => {
            let usd = fill_side(sold, (*sale, value, unit), USD)?;
            fill_side(paid, (*purchase, usd * unit, unit), bought)?
        }
        _ => unreachable!(),
    };
    let fee = match u32_at(&state.pair, 2) {
        NO_FEE => u32_at(&state.assets[0], 2) + u32_at(&state.assets[1], 2),
        fee => fee,
    } as u128;
    let output = output as u128 * (1_000_000 - fee) / 1_000_000;
    Ok((output as u64, after))
}

/// The first and the summed sizes, in USD, of the records a trade of token `input` fills: the
/// smaller over its ladders.
fn ladder_usd(state: &State, input: usize) -> (f64, f64) {
    let (mut state, usd) = (state.clone(), 1e10 * word(&state.oracle, SIZE_UNIT) as f64);
    let (mut first, mut total) = (f64::MAX, f64::MAX);
    for (ladder, side) in legs(&mut state, input) {
        let records = ladder.chunks_exact(RECORD);
        let ours = records.take_while(|r| r[0] != 0).filter(|r| r[0] == side);
        let sizes: Vec<f64> = ours
            .map(|r| word(r, 5).min(word(r, 13)) as f64 / usd)
            .collect();
        (first, total) = (first.min(sizes[0]), total.min(sizes.iter().sum()));
    }
    (first, total)
}

/// A trade fills its side's records slice by slice, each at its own spread, and takes each slice
/// off the record's remaining size. `quote` predicts the output and the ladders the swap leaves to
/// the unit, inside the first tier, across tiers and deep into the ladder; a trade past the last
/// record is refused.
#[tokio::test]
async fn scorch_ladder_prices_each_slice_at_its_own_tier() {
    let live = live().await;
    let huge = [("amount", json!(u64::MAX / 4))];
    for pair in [&live.own, &live.shared] {
        let state = State::of(&live, pair);
        let mut deep = state.clone();
        for vault in &mut deep.vaults {
            *vault = apply_raw("scorch-vault-balance", vault, &huge);
        }
        for input in 0..2 {
            let (first, total) = ladder_usd(&state, input);
            for (state, usd, fills) in [
                (&state, state.trade_usd(), true),
                (&state, 3.0 * first, true),
                (&deep, 0.9 * total, true),
                (&deep, 1.1 * total, false),
            ] {
                let context = format!("{} input {input}, ${usd:.2}", pair.label());
                let amount_in = state.worth(input, usd);
                let ladders = |(output, after): (u64, State)| (output, after.pair, after.assets);
                let swapped = swap_into(&live, pair, state, input, amount_in, state.clock());
                let quoted = quote(state, input, amount_in).map(ladders);
                assert_eq!(swapped.is_ok(), fills, "{context}");
                assert_eq!(swapped.map(ladders), quoted, "{context}");
            }
        }
    }
}

/// The walk behind `quote`, written through `scorch-pair-size-impact`: one side's records in record
/// order until the trade is filled. Swaps use a tier up until its remaining is raised again. Side
/// bytes and the size unit, which no template writes, are edited by hand.
#[tokio::test]
async fn scorch_ladder_walks_its_side_in_record_order() {
    let live = live().await;
    let pair = &live.own;
    let base = State::of(&live, pair);
    let (first, _) = ladder_usd(&base, 0);
    let (inside, across) = (base.worth(0, base.trade_usd()), base.worth(0, 3.0 * first));
    let sized = |state: &State, entries: &[(String, Value)]| State {
        pair: apply_raw("scorch-pair-size-impact", &state.pair, entries),
        ..state.clone()
    };
    let cap = word(&base.pair, PAIR_LADDER + 13);
    let wide = sized(&base, &[(tier_key(2, "spread"), json!(100_000))]);
    // Ladder sizes are USD x 10^10 per size unit; half the trade spills past the first tier.
    let half_trade = (base.trade_usd() / 2.0 * 1e10) as u64 * word(&base.oracle, SIZE_UNIT);
    let capped = sized(&wide, &[(tier_key(0, "cap"), json!(half_trade))]);
    let thin = sized(&base, &[(tier_key(0, "remaining"), json!(cap / 2))]);
    let zeroed = |k| TIER_FIELDS.map(|f| (tier_key(k, f), json!(0)));
    let other = sized(
        &base,
        &(1..24).step_by(2).flat_map(zeroed).collect::<Vec<_>>(),
    );
    let mut wide_first = wide.clone();
    wide_first.pair[PAIR_LADDER..][..3 * RECORD].rotate_left(2 * RECORD);
    let side = |record: usize, side: u8| {
        let mut state = base.clone();
        state.pair[PAIR_LADDER + record * RECORD] = side;
        state
    };
    let mut unit = base.clone();
    put(&mut unit.oracle, SIZE_UNIT, 2);
    let swap = |state: &State, amount_in| swap_at(&live, pair, state, 0, amount_in, state.clock());
    let quoted = |state: &State, amount_in| quote(state, 0, amount_in).map(|(output, _)| output);
    for (what, state, amount_in, moves) in [
        ("purchase records zeroed", &other, across, false),
        ("sale tier 2 at 10%", &wide, inside, false),
        ("sale tier 2 at 10%", &wide, across, true),
        ("sale tier 1 cap below the trade", &capped, inside, true),
        ("sale tier 2 at 10%, moved first", &wide_first, inside, true),
        ("sale tier 1 at half its remaining", &thin, across, true),
        ("side 3 on purchase tier 1", &side(1, 3), inside, false),
        ("side 3 on purchase tier 1", &side(1, 3), across, true),
        ("side 0 on sale tier 2", &side(2, 0), across, true),
        ("size unit 2", &unit, across, true),
    ] {
        let context = format!("{}: {what}, amount {amount_in}", pair.label());
        let result = swap(state, amount_in);
        assert_eq!(result, quoted(state, amount_in), "{context}");
        let moved = result != swap(&base, amount_in);
        assert_eq!(moved, moves, "{context}: {result:?}");
    }

    // Swaps of one first-tier size each, chained, run tier 1 dry; raising remaining reopens it.
    let (amount_in, remaining) = (base.worth(0, first), word(&wide.pair, PAIR_LADDER + 5));
    let (mut state, mut outputs) = (wide.clone(), Vec::new());
    for _ in 0..=remaining / cap {
        let (output, after) = swap_into(&live, pair, &state, 0, amount_in, state.clock()).unwrap();
        assert_eq!(
            Ok(output),
            quoted(&state, amount_in),
            "swap {}",
            outputs.len()
        );
        (state, outputs) = (after, [outputs, vec![output]].concat());
    }
    assert!(outputs.last() < outputs.first(), "{outputs:?}");
    let refilled = sized(&state, &[(tier_key(0, "remaining"), json!(remaining))]);
    assert_eq!(swap(&refilled, amount_in), Ok(outputs[0]), "{outputs:?}");
}
