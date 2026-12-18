//! OnRe integration tests. They fetch real mainnet accounts and the deployed program, so they need
//! a network connection and `--features integration-tests`. `SURFPOOL_TEST_RPC_URL` overrides the
//! endpoint.
//!
//! The program's own `quote_swap_sell` and `quote_swap_buy` are the readers: they run the checks
//! and the pricing of a real swap and return the result, so each test asserts on what they return.

use std::collections::HashMap;

use solana_account::Account;
use solana_clock::Clock;
use solana_commitment_config::CommitmentConfig;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_loader_v3_interface::state::UpgradeableLoaderState;
use solana_pubkey::Pubkey;
use solana_signer::Signer;
use solana_transaction::Transaction;
use surfpool_types::{AccountAddress, DEFAULT_MAINNET_RPC_URL, OverrideInstance, Scenario};

use crate::{
    scenarios::TemplateRegistry,
    surfnet::{locker::SurfnetSvmLocker, remote::SurfnetRemoteClient, svm::SurfnetSvm},
};

const RPC_URL_ENV: &str = "SURFPOOL_TEST_RPC_URL";
const PROGRAM: Pubkey = Pubkey::from_str_const("onreuGhHHgVzMWSkj2oQDLDtvvGvoepBPkqyaubFcwe");
const ONYC: Pubkey = Pubkey::from_str_const("5Y8NV33Vv7WbnLfq3zBcKSdYPrk7g2KoiQoe7M2tcxp5");
/// The stablecoin of the one offer that has an instant swap pair.
const USDG: Pubkey = Pubkey::from_str_const("2u1tszSeqZ3qBWF3uNGPFc8TzMk2tdiwknnRMWGWjGWH");
const TOKEN_2022: Pubkey = Pubkey::from_str_const("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
const ATA_PROGRAM: Pubkey = Pubkey::from_str_const("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
const BPF_LOADER_UPGRADEABLE: Pubkey =
    Pubkey::from_str_const("BPFLoaderUpgradeab1e11111111111111111111111");
const CLOCK: Pubkey = Pubkey::from_str_const("SysvarC1ock11111111111111111111111111111111");

const QUOTE_SWAP_SELL: [u8; 8] = [198, 1, 48, 226, 172, 136, 51, 251];
const QUOTE_SWAP_BUY: [u8; 8] = [229, 148, 9, 48, 34, 165, 115, 166];

const OFFER_DISABLED: u32 = 6112;
const KILL_SWITCH_ACTIVATED: u32 = 6024;
const REDEMPTION_OFFER_DISABLED: u32 = 6113;
const PROP_AMM_PAIR_DISABLED: u32 = 6129;

/// Slot 9 of an offer's ten 40-byte vectors, which start after the discriminator and two mints.
const VECTOR_9: std::ops::Range<usize> = 432..472;
const TOKEN_ACCOUNT_AMOUNT: std::ops::Range<usize> = 64..72;

const SELL_AMOUNT: u64 = 1_000_000_000_000;
const BUY_AMOUNT: u64 = 1_000_000_000;

fn pda(seeds: &[&[u8]]) -> Pubkey {
    Pubkey::find_program_address(seeds, &PROGRAM).0
}

struct Addresses {
    offer: Pubkey,
    pair: Pubkey,
    redemption_offer: Pubkey,
    state: Pubkey,
    vault_authority: Pubkey,
    vault: Pubkey,
    market_stats: Pubkey,
}

fn addresses() -> Addresses {
    let offer = pda(&[b"offer", USDG.as_ref(), ONYC.as_ref()]);
    let vault_authority = pda(&[b"redemption_offer_vault_authority"]);
    Addresses {
        offer,
        pair: pda(&[b"prop_amm_pair", offer.as_ref()]),
        redemption_offer: pda(&[b"redemption_offer", ONYC.as_ref(), USDG.as_ref()]),
        state: pda(&[b"state"]),
        vault_authority,
        vault: Pubkey::find_program_address(
            &[vault_authority.as_ref(), TOKEN_2022.as_ref(), USDG.as_ref()],
            &ATA_PROGRAM,
        )
        .0,
        market_stats: pda(&[b"market_stats"]),
    }
}

/// Fetches the accounts in one request, so every account returned is from the same slot.
async fn fetch(addresses: &[Pubkey]) -> Vec<Account> {
    SurfnetRemoteClient::new(
        std::env::var(RPC_URL_ENV).unwrap_or_else(|_| DEFAULT_MAINNET_RPC_URL.to_string()),
    )
    .get_multiple_accounts(addresses, CommitmentConfig::confirmed())
    .await
    .unwrap_or_else(|e| panic!("failed to fetch {addresses:?} from mainnet: {e}"))
    .into_iter()
    .zip(addresses)
    .map(|(result, address)| {
        result.map_account().unwrap_or_else(|_| {
            panic!("{address} no longer exists on mainnet; the test needs a new address")
        })
    })
    .collect()
}

/// A local SVM holding the deployed program, the USDG pair's accounts and the mainnet clock.
async fn local_svm() -> (SurfnetSvmLocker, Addresses, Clock) {
    let a = addresses();
    let programdata = Pubkey::find_program_address(&[PROGRAM.as_ref()], &BPF_LOADER_UPGRADEABLE).0;
    let state_accounts = [
        a.offer,
        a.pair,
        a.redemption_offer,
        a.state,
        a.vault,
        a.market_stats,
        ONYC,
        USDG,
    ];
    let mut fetched = fetch(&[state_accounts.as_slice(), &[programdata, CLOCK]].concat()).await;
    let clock: Clock = bincode::deserialize(&fetched.pop().unwrap().data).unwrap();
    let programdata = fetched.pop().unwrap();

    let (svm, _events_rx, _geyser_rx) = SurfnetSvm::default();
    let locker = SurfnetSvmLocker::new(svm);
    locker.with_svm_writer(|svm| {
        svm.inner
            .svm
            .add_program(
                PROGRAM,
                &programdata.data[UpgradeableLoaderState::size_of_programdata_metadata()..],
            )
            .unwrap();
        svm.inner.set_sysvar(&clock);
        for (address, account) in state_accounts.iter().zip(fetched) {
            svm.set_account(address, account).unwrap();
        }
    });
    (locker, a, clock)
}

fn account(locker: &SurfnetSvmLocker, address: &Pubkey) -> Account {
    locker
        .with_svm_reader(|svm| svm.get_account(address))
        .unwrap()
        .expect("the account should exist")
}

/// Registers and plays a one-override scenario at `slot`.
async fn play(
    locker: &SurfnetSvmLocker,
    slot: u64,
    template: &str,
    address: Pubkey,
    values: &[(&str, serde_json::Value)],
) {
    let mut scenario = Scenario::new("OnRe".to_string(), template.to_string());
    scenario.add_override(
        OverrideInstance::new(
            template.to_string(),
            0,
            AccountAddress::Pubkey(address.to_string()),
        )
        .with_values(
            values
                .iter()
                .map(|(path, value)| (path.to_string(), value.clone()))
                .collect(),
        ),
    );
    locker.register_scenario(scenario, Some(slot)).unwrap();
    locker
        .materialize_overrides_for_slot(&None, slot)
        .await
        .unwrap();
}

/// The fields of the program's `SwapQuote` the tests assert on.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Quote {
    fee: u64,
    out: u64,
    price: u64,
}

/// Runs a quote instruction and decodes the Borsh `SwapQuote` it returns: three pubkeys, then
/// token_in_amount, token_in_net_amount, token_in_fee_amount, token_out_amount, minimum_out and
/// current_price. A failed quote returns its error.
fn quote(
    locker: &SurfnetSvmLocker,
    discriminator: [u8; 8],
    accounts: &[Pubkey],
    amount: u64,
) -> Result<Quote, String> {
    let payer = Keypair::new();
    locker.with_svm_writer(|svm| {
        svm.inner.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
        let transaction = Transaction::new_signed_with_payer(
            &[Instruction {
                program_id: PROGRAM,
                accounts: accounts
                    .iter()
                    .map(|address| AccountMeta::new_readonly(*address, false))
                    .collect(),
                data: [discriminator.as_slice(), &amount.to_le_bytes()].concat(),
            }],
            Some(&payer.pubkey()),
            &[&payer],
            svm.inner.svm.latest_blockhash(),
        );
        let data = svm
            .inner
            .send_transaction(transaction)
            .map(|meta| meta.return_data.data)
            .map_err(|failed| format!("{:?}, logs: {:?}", failed.err, failed.meta.logs))?;
        let u64_at =
            |offset: usize| u64::from_le_bytes(data[offset..offset + 8].try_into().unwrap());
        Ok(Quote {
            fee: u64_at(112),
            out: u64_at(120),
            price: u64_at(136),
        })
    })
}

fn sell(locker: &SurfnetSvmLocker, a: &Addresses, amount: u64) -> Result<Quote, String> {
    quote(
        locker,
        QUOTE_SWAP_SELL,
        &[
            a.offer,
            a.pair,
            a.redemption_offer,
            a.state,
            a.vault_authority,
            a.vault,
            ONYC,
            USDG,
            TOKEN_2022,
            a.market_stats,
        ],
        amount,
    )
}

fn assert_fails_with(result: Result<Quote, String>, code: u32) {
    let error = result.expect_err("the quote should fail");
    assert!(error.contains(&format!("Custom({code})")), "{error}");
}

#[tokio::test]
async fn live_accounts_round_trip_unchanged() {
    let a = addresses();
    let registry = TemplateRegistry::new();
    let cases = [
        ("onre-offer", a.offer),
        ("onre-state", a.state),
        ("onre-market-stats", a.market_stats),
        ("onre-redemption-offer", a.redemption_offer),
        ("onre-prop-amm-pair", a.pair),
    ];
    let accounts = fetch(&cases.map(|(_, address)| address)).await;
    let (svm, _events_rx, _geyser_rx) = SurfnetSvm::default();

    for ((id, address), account) in cases.into_iter().zip(accounts) {
        let template = registry.get(id).expect(id);
        if let Some(singleton) = template.address.resolve_simple() {
            assert_eq!(singleton, address, "{id} names another address");
        }
        let forged = svm
            .get_forged_account_data(&address, &account.data, template.idl(), &HashMap::new())
            .unwrap_or_else(|e| panic!("{id} should decode with the bundled IDL: {e}"));
        assert_eq!(forged, account.data, "{id} changed on a no-op round trip");

        // The filters the template's llm_context gives a model to find the account.
        let llm_context = template.llm_context.as_deref().unwrap_or_default();
        for (lookup, size, mint_offset) in [
            ("onre-offer", 608, 8),
            ("onre-redemption-offer", 256, 72),
            ("onre-prop-amm-pair", 460, 40),
        ] {
            if id == lookup {
                assert_eq!(account.data.len(), size, "{id} size");
                assert_eq!(
                    &account.data[mint_offset..mint_offset + 32],
                    USDG.as_ref(),
                    "{id} stablecoin mint offset"
                );
                assert!(llm_context.contains(&format!("dataSize {size}")), "{id}");
                assert!(
                    llm_context.contains(&format!("offset {mint_offset}")),
                    "{id}"
                );
            }
        }
        if id == "onre-redemption-offer" {
            assert!(llm_context.contains(&a.vault_authority.to_string()));
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn sell_quote_follows_the_overrides() {
    let (locker, a, clock) = local_svm().await;
    let live = sell(&locker, &a, SELL_AMOUNT).expect("the live pair should quote");

    // A new vector in slot 9 reprices the offer and touches nothing else.
    let before = account(&locker, &a.offer).data;
    let price = live.price / 2;
    play(
        &locker,
        100,
        "onre-offer",
        a.offer,
        &[
            (
                "vectors.9.start_time",
                serde_json::json!(clock.unix_timestamp),
            ),
            (
                "vectors.9.base_time",
                serde_json::json!(clock.unix_timestamp),
            ),
            ("vectors.9.base_price", serde_json::json!(price)),
            ("vectors.9.apr", serde_json::json!(0)),
            ("vectors.9.price_fix_duration", serde_json::json!(86_400)),
        ],
    )
    .await;
    let after = account(&locker, &a.offer).data;
    assert_eq!(after.len(), before.len());
    assert!(
        (0..before.len())
            .filter(|i| before[*i] != after[*i])
            .all(|i| VECTOR_9.contains(&i)),
        "the override wrote outside slot 9"
    );
    let repriced = sell(&locker, &a, SELL_AMOUNT).unwrap();
    assert_eq!(repriced.price, price);
    assert!(repriced.out < live.out, "{repriced:?} vs {live:?}");

    // Size the sell to a quarter of the vault and clear the epoch's sell history, so the wall
    // depends only on this sell and on the values written below.
    play(
        &locker,
        101,
        "onre-prop-amm-pair",
        a.pair,
        &[
            ("curr_sell_value_stable", serde_json::json!(0)),
            ("curr_buy_value_stable", serde_json::json!(0)),
            ("prev_net_sell_value_stable", serde_json::json!(0)),
            ("curr_sell_trade_count", serde_json::json!(0)),
        ],
    )
    .await;
    let vault = u64::from_le_bytes(
        account(&locker, &a.vault).data[TOKEN_ACCOUNT_AMOUNT]
            .try_into()
            .unwrap(),
    );
    let amount = (SELL_AMOUNT as u128 * (vault / 4) as u128 / repriced.out as u128) as u64;
    // A whole number of ONyc, so the fees below divide exactly.
    let amount = amount - amount % 1_000_000_000;

    // The instant sell fee is charged on the ONyc sold. A zero vault target leaves the whole
    // vault as the wall.
    play(
        &locker,
        102,
        "onre-redemption-offer",
        a.redemption_offer,
        &[
            ("fee_basis_points_prop_amm_sell", serde_json::json!(500)),
            ("vault_target_bps", serde_json::json!(0)),
        ],
    )
    .await;
    assert_eq!(sell(&locker, &a, amount).unwrap().fee, amount / 20);

    // The pair's minimum fee replaces a smaller one.
    play(
        &locker,
        103,
        "onre-prop-amm-pair",
        a.pair,
        &[("minimum_sell_haircut_onyc", serde_json::json!(amount / 10))],
    )
    .await;
    let mut last = sell(&locker, &a, amount).unwrap();
    assert_eq!(last.fee, amount / 10);

    // Each curve lever on its own makes the same sell pay less.
    let levers = [
        ("curve_peg_haircut_bps", 10_000),
        ("curve_exponent_scaled", 10_000),
        ("wall_sensitivity_scaled", 100_000),
    ];
    for (slot, (path, value)) in (104..).zip(levers) {
        play(
            &locker,
            slot,
            "onre-prop-amm-pair",
            a.pair,
            &[(path, serde_json::json!(value))],
        )
        .await;
        let harsher = sell(&locker, &a, amount).unwrap();
        assert!(harsher.out < last.out, "{path}: {harsher:?} vs {last:?}");
        last = harsher;
    }

    // A vault target caps the wall at a share of the published TVL. Here 1% of TVL is 5% more
    // than the sell's value, a smaller wall than the one above. TVL has 9 decimals, USDG has 6.
    let value = (amount - last.fee) as u128 * price as u128 / 1_000_000_000_000;
    play(
        &locker,
        107,
        "onre-redemption-offer",
        a.redemption_offer,
        &[("vault_target_bps", serde_json::json!(100))],
    )
    .await;
    play(
        &locker,
        108,
        "onre-market-stats",
        a.market_stats,
        &[("tvl", serde_json::json!((value * 21 / 20 * 100_000) as u64))],
    )
    .await;
    let capped = sell(&locker, &a, amount).unwrap();
    assert!(capped.out < last.out, "{capped:?} vs {last:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn buy_quote_charges_the_overridden_fee() {
    let (locker, a, _clock) = local_svm().await;
    let accounts = [a.offer, a.pair, a.state, USDG, ONYC];
    let live = quote(&locker, QUOTE_SWAP_BUY, &accounts, BUY_AMOUNT).unwrap();

    play(
        &locker,
        100,
        "onre-offer",
        a.offer,
        &[("fee_basis_points_permissionless", serde_json::json!(100))],
    )
    .await;
    let with_fee = quote(&locker, QUOTE_SWAP_BUY, &accounts, BUY_AMOUNT).unwrap();
    assert_eq!(with_fee.fee, BUY_AMOUNT / 100);
    assert_eq!(with_fee.price, live.price);
    assert!(with_fee.out < live.out, "{with_fee:?} vs {live:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn each_switch_stops_the_quote_and_releases_it() {
    let (locker, a, _clock) = local_svm().await;
    let on = serde_json::json!(1);
    let off = serde_json::json!(0);
    let switches = [
        ("onre-offer", a.offer, "disabled", &on, &off, OFFER_DISABLED),
        (
            "onre-state",
            a.state,
            "is_killed",
            &serde_json::json!(true),
            &serde_json::json!(false),
            KILL_SWITCH_ACTIVATED,
        ),
        (
            "onre-redemption-offer",
            a.redemption_offer,
            "disabled",
            &on,
            &off,
            REDEMPTION_OFFER_DISABLED,
        ),
        (
            "onre-prop-amm-pair",
            a.pair,
            "enabled",
            &serde_json::json!(false),
            &serde_json::json!(true),
            PROP_AMM_PAIR_DISABLED,
        ),
    ];

    let mut slot = 100;
    for (template, address, path, stop, release, code) in switches {
        play(&locker, slot, template, address, &[(path, stop.clone())]).await;
        assert_fails_with(sell(&locker, &a, SELL_AMOUNT), code);
        play(
            &locker,
            slot + 1,
            template,
            address,
            &[(path, release.clone())],
        )
        .await;
        sell(&locker, &a, SELL_AMOUNT)
            .unwrap_or_else(|e| panic!("{template} {path} did not release: {e}"));
        slot += 2;
    }
}
