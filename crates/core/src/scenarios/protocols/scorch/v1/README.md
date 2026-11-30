# Scorch

A proprietary market maker (PMM), not an AMM. Seven templates control the oracle price of each
token, the fees and spreads Scorch quotes, the reference band every fill is checked against, trading
status, and vault inventory.

Scorch runs as two programs. The router takes the swap, holds every vault under one authority and
pays out; it asks the core program for the output. The core program prices from one shared oracle,
an asset account per token and a pair account per pair. Neither publishes an IDL, so the templates
write raw offsets.

Programs: router `SCoRcH8c2dpjvcJD6FiPbCSQyQgu3PcUAWj2Xxx3mqn`, core
`ojh19ojaKduoJZuaJADhcVGp4xt1TcdAvZmpVsCorch`.

## Template index

| Template               | Account | Overrides                                                        |
| ---------------------- | ------- | ---------------------------------------------------------------- |
| `scorch-asset-spread`  | asset   | a token's fee and first-tier spreads, on pairs priced by assets  |
| `scorch-price-band`    | asset   | the reference price and band that every fill is checked against  |
| `scorch-asset-status`  | asset   | whether the token trades on any pair                             |
| `scorch-pair-spread`   | pair    | a pair's own fee, and the first-tier spreads of its own ladder   |
| `scorch-pair-status`   | pair    | whether one pair trades                                          |
| `scorch-vault-balance` | vault   | how many tokens Scorch can pay out, on every pair of the token   |
| `scorch-oracle-price`  | oracle  | the price Scorch quotes a token at, on every pair of the token   |

An asset account is shared by every pair of its token, and so are its vault and its oracle row:
changing any of them moves SOL/USDC and SOL/USDT alike.

## Number formats

| You'll see          | It means                                      | Example                               |
| ------------------- | --------------------------------------------- | ------------------------------------- |
| `fee`, `*_spread`   | millionths of the output                      | `100` = 1 bp, `10000` = 1%            |
| `fee` 4294967295    | no fee of this account                        | a pair then takes its tokens' fees    |
| `reference_price`   | USD per whole token × 2^80, decimal string    | $1 → `"1208925819614629174706176"`    |
| `band`              | millionths, 1 to 999999                       | `300000` = 30%                        |
| `status`            | 1 trades, 0 halts                             | `0`                                   |
| vault `amount`      | that mint's smallest unit                     | `1000000` = 1 USDC                    |
| `prices.<i>.price`  | plain price × 131072; USD per smallest unit is plain / (scale × 10^10) | SOL at $140 (scale 10000) → `"1835008000000"` |

### Layout

| Account      | Size | Offset         | Field                                    | Encoding                 | Written by             |
| ------------ | ---- | -------------- | ---------------------------------------- | ------------------------ | ---------------------- |
| Oracle       | 4144 | 210 + 32 × i   | price of asset index `i`                 | rotated, XOR-masked u64  | `scorch-oracle-price`  |
| Oracle       | 4144 | 218 + 32 × i   | price scale                              | u64, a power of ten      | read only              |
| Oracle       | 4144 | 226 + 32 × i   | slot the price was published in          | u64                      | keep-alive (all 96)    |
| Oracle       | 4144 | 234 + 32 × i   | unix milliseconds of publication         | u64 XOR `0x19976b95796`  | keep-alive (all 96)    |
| Oracle       | 4144 | 3282           | records `[u8 type][u16 length][payload]`; type 5 is the slot factor, `200` | records | read only |
| AssetConfig  | 624  | 0              | tag `1`                                  | u8                       | read only              |
| AssetConfig  | 624  | 1              | `status`; bit 0 set means trading        | u8                       | `scorch-asset-status`  |
| AssetConfig  | 624  | 2              | `fee`; `0xffffffff` means none           | u32                      | `scorch-asset-spread`  |
| AssetConfig  | 624  | 6              | a term applied to entries 2 or more slots old; `0xffffffff` means none | u32 | read only |
| AssetConfig  | 624  | 10             | age limit of the token's entry; `0xffffffff` means none | u32       | read only              |
| AssetConfig  | 624  | 14             | asset index `i`                          | u16                      | read only              |
| AssetConfig  | 624  | 16             | mint                                     | pubkey                   | read only              |
| AssetConfig  | 624  | 48             | vault                                    | pubkey                   | read only              |
| AssetConfig  | 624  | 88             | ladder: up to 24 records of 21 bytes, side 1 sale or 2 purchase, 0 ends | side u8, spread u32, two sizes u64 | read only |
| AssetConfig  | 624  | 89             | `sale_spread`, first tier                | u32                      | `scorch-asset-spread`  |
| AssetConfig  | 624  | 110            | `purchase_spread`, first tier            | u32                      | `scorch-asset-spread`  |
| AssetConfig  | 624  | 592            | record header: type `6`, length `29`     | u8, u16                  | read only              |
| AssetConfig  | 624  | 595            | `reference_price`                        | u128, USD × 2^80         | `scorch-price-band`    |
| AssetConfig  | 624  | 611            | `band`                                   | u32                      | `scorch-price-band`    |
| AssetConfig  | 624  | 615            | mint decimals                            | u8                       | read only              |
| PairConfig   | 658  | 0              | tag `2`                                  | u8                       | read only              |
| PairConfig   | 658  | 1              | `status`; bit 0 set means trading        | u8                       | `scorch-pair-status`   |
| PairConfig   | 658  | 2              | `fee`; `0xffffffff` takes the tokens' fees | u32                    | `scorch-pair-spread`   |
| PairConfig   | 658  | 6, 10          | the same two fields as on the asset      | u32                      | read only              |
| PairConfig   | 658  | 16, 82         | first and second mint                    | pubkey                   | read only              |
| PairConfig   | 658  | 48, 114        | first and second vault                   | pubkey                   | read only              |
| PairConfig   | 658  | 154            | own ladder, laid out like the asset's; side `0` takes the tokens' ladders | 21-byte records | read only |
| PairConfig   | 658  | 155            | `sale_spread` of the first token         | u32                      | `scorch-pair-spread`   |
| PairConfig   | 658  | 176            | `purchase_spread` of the first token     | u32                      | `scorch-pair-spread`   |
| TokenAccount | 165+ | 64             | `amount`                                 | u64                      | `scorch-vault-balance` |

Some tokens, PUMP among them, are Token-2022 mints. Their vaults are longer than 165 bytes: the
account type and extensions follow the base, and `amount` stays at 64. These mints carry no transfer
fee and their transfer hook names no program, so a swap pays exactly the output Scorch quotes.

The oracle `HLixVmXdBqzP1sXT9au4BHcvUjDgx5ev16cEJdd9tUSM` is the core program's address for the seed
`oracle`. The vault authority `EHcege7dok1iYs7SxL2XzDPvhg6XzMVcx2V5SkMUurJP` is the router's address
for the seed `authority`.

The oracle holds one row per asset index `i`, the u16 at byte 14 of the token's asset account. The
price property is written `prices.0.price`, and an override replaces the `0` with `i`:
`prices.5.price` writes bytes 210 + 32 × 5 onward. An index of 96 or more is refused. Scorch stores
`rotl(plain XOR key, 17)`, which equals `(plain × 2^17) XOR rotl(key, 17)` for any plain price below
2^47; the template's mask is `rotl(key, 17)`, so it takes the price times 131072.

## Picking accounts

`scorch-oracle-price` defaults to the one oracle. The other templates have no default account, and
the backend embeds no catalog. Every account is found on the core program with `getProgramAccounts`,
which each template's LLM guidance spells out:

- an asset account by size 624 and its mint at offset 16;
- a pair by size 658 and its two mints at offsets 16 and 82, in either order;
- a vault at bytes 48..80 of its token's asset account. It is a token account owned by the vault
  authority;
- an asset index at bytes 14..16 of the token's asset account, with the row's scale at
  218 + 32 × `i` of the oracle.

A pair takes its fee from its two asset accounts while its `fee` (bytes 2..6) is `0xffffffff`, and its
spreads while its byte 154 is `0`. Live pairs either have both of their own or neither.

Use `fetchBeforeUse: true` so the selected account is loaded into the local VM from the upstream
datasource before its bytes are changed. A later override that builds on an earlier one in the same
scenario uses `false`, or the re-fetch undoes the earlier write. Every price override writes the same
oracle, so a second one with `true` puts the first token's price back.

## Keep-alive (Surfpool handles it)

On mainnet Scorch's maker republishes every asset's oracle entry every slot: price, slot and
publication time. A swap is refused with `Custom(5460)` once a token's entry is too many slots old:
the age in slots times the oracle's slot factor (`200`) may not exceed the age limit at byte 10 of
each token's account and of the pair's (`600` on live accounts, so 3 slots). It is refused with
`Custom(5464)` when an entry's publication time is more than 3000 ms from the Clock, either way.

Nobody runs the maker against a surfnet, so from the slot any Scorch override plays, Surfpool stamps
the current slot and the Clock's time into all 96 entries of the oracle every slot
([keep-alive](../../../README.md#keep-alive)). The prices stay as stored. Stamping every entry with
one value also keeps an entry's lag behind the newest entry at 0, which another pricing path of the
program measures. Keep-alive stamps after the slot's overrides and only writes the slot and time, so
a price that `scorch-oracle-price` wrote stays. There is nothing to schedule.

## How the price applies

The oracle prices token X in token Y at the ratio of their rows:

```text
price = plain / (scale × 10^10)          # USD per smallest unit
fair  = amount_in × price_X / price_Y
```

A sale of X therefore returns 1% more when X's price is 1% higher, and 1/1.01 as much when Y's is.
Scorch rounds its output to a step before the fee and spreads, up to about 7 × 10^-5 of a live fill.

A price of 0 is accepted. A sale of that token then pays nothing, and a purchase of it is refused
with `Custom(5894)`.

## How the fee and spreads apply

A swap from token X to token Y pays one fee and two spreads:

```text
output = fair × (1 - fee / 10^6) / (1 + sale_spread / 10^6) / (1 + purchase_spread / 10^6)
```

The fee is the pair's own `fee`, or `fee_X + fee_Y` from the asset accounts when the pair's is
`0xffffffff`. The spreads come from the pair's ladder when it has one: a sale of its first token pays
the pair's `sale_spread`, a purchase pays its `purchase_spread`. Without a pair ladder, X's
`sale_spread` and Y's `purchase_spread` apply. The opposite records change nothing for that
direction.

The spreads above are each ladder's first tier, which prices small trades: tens of USD on live pair
ladders, a few hundred on asset ladders. Larger trades also price from later tiers, which the
templates leave as stored.

## How the band applies

On a pair whose first token is A, let R be A's `reference_price` divided by the second token's.
Scorch refuses a sale of A that fills above `R × (1 + band)` and a purchase of A that fills below
`R × (1 - band)`, with `Custom(5465)`. The tighter of the two tokens' bands applies, and the check
uses the fill after fees and spreads. Live tokens store a band of 30%.

## Scenario ideas

### A token's price drops 5%

1. Find the token's asset index `i` and its row's scale as `scorch-oracle-price` describes.
2. Set `prices.<i>.price` to `round(0.95 × usd × scale × 10^10 / 10^decimals) × 131072`.
3. Every pair of the token quotes it 5% lower: a sale of it returns 0.95 times as much. 5% stays
   inside the live 30% band; for a move past it, also set the token's `reference_price` in
   `scorch-price-band`, or the move is refused with `Custom(5465)`.

### Selling one token gets 1% worse everywhere

1. Find the token's asset account in `scorch-asset-spread`.
2. Set `sale_spread` to the stored value plus `10000`.
3. Compare a small sale of the token on a pair priced by assets with an unchanged control run.

### The maker refuses to sell a token cheaply

1. In `scorch-price-band`, set the token's `reference_price` to half its market price.
2. Every sale of the token is refused with `Custom(5465)`; purchases still fill.

### A token or a pair stops trading

1. Set `status` to `0` in `scorch-asset-status` to halt the token on every pair, or in
   `scorch-pair-status` to halt one pair.
2. Every swap of it fails with `Custom(5459)`; set `status` back to `1` to resume.

### Scorch cannot pay out one token

1. In `scorch-vault-balance`, lower the token's vault below a swap's output.
2. That swap fails with `Custom(5889)` on every pair of the token; swaps that sell the token still fill.

# Recipes

## Quote a fixed spread on a pair priced by assets

```text
template: scorch-asset-spread      # on both tokens' asset accounts
fee: 0
sale_spread: 2500                  # 25 bps
purchase_spread: 2500
```

## Quote a fixed spread on a pair with its own ladder

```text
template: scorch-pair-spread
fee: 0
sale_spread: 2500
purchase_spread: 2500
```

`fee` works on every pair. The spreads change something only on a pair with its own ladder: check its
byte 154 first, and use `scorch-asset-spread` on its tokens when it is `0`.

## Reduce inventory or make a direction unfillable

```text
template: scorch-vault-balance
account: <vault at asset bytes 48..80>
amount:  <smaller raw token amount>
```

The vault must hold the output before Scorch's fee: a vault holding exactly the output is refused.
A thin vault that can still pay fills at the same rate.

# Troubleshooting

| Symptom                                              | Fix                                                                                 |
| ---------------------------------------------------- | ----------------------------------------------------------------------------------- |
| `Custom(5459)` (`0x1553`)                            | A token or the pair has `status` 0; set it to 1                                     |
| `Custom(5460)` (`0x1554`)                            | An oracle entry is more than 3 slots old: no Scorch override has played, so nothing republishes the oracle |
| `Custom(5464)` (`0x1558`)                            | An oracle entry is more than 3 seconds from the Clock: no Scorch override has played |
| `Custom(5465)` (`0x1559`)                            | The fill is outside the price band; move `scorch-price-band` on either token        |
| `Custom(5889)` (`0x1701`)                            | The bought token's vault cannot cover the output and fee                            |
| `Custom(5895)` (`0x1707`) after `scorch-oracle-price` | The value was not multiplied by 131072, so Scorch reads a price far too large      |
| `Custom(5894)` (`0x1706`) after `scorch-oracle-price` | The bought token's price is 0                                                      |
| `scorch-oracle-price` moves another token or nothing | Replace the `0` in `prices.0.price` with the token's asset index (byte 14 of its asset account) |
| An earlier price override is gone                    | A later override on the oracle used `fetchBeforeUse: true`; use `false`             |
| `scorch-pair-spread` spreads change nothing          | The pair has no ladder (byte 154 is 0); use `scorch-asset-spread` on its tokens     |
| `InvalidAccountData` after `scorch-price-band`       | `band` is 0 or at least 1000000                                                     |
| A spread override changes nothing                    | The pair has its own ladder, the record prices the other direction, the trade is past the first tier, or the token has no ladder (asset bytes 88 and 109 are 0) |
| A vault balance returns after a swap                 | Remove the later vault reset; it is undoing transaction-owned state                 |
