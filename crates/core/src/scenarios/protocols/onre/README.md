# OnRe

OnRe issues and redeems ONyc, a yield-bearing token backed by reinsurance capital, against a
stablecoin. Five templates cover the price, the fees, the switches and the instant-sell curve. For
how scenarios work in general see the [scenarios README](../../README.md).

# Template index

**OnRe** &middot; `onreuGhHHgVzMWSkj2oQDLDtvvGvoepBPkqyaubFcwe`

| Template | Overrides |
|---|---|
| `onre-offer` | an offer's price, mint fees and switches |
| `onre-state` | the kill switch and the mint caps |
| `onre-market-stats` | the NAV, APY, TVL and supply snapshot readers consume |
| `onre-redemption-offer` | a redemption offer's fees, vault target and switch |
| `onre-prop-amm-pair` | an instant swap pair's sell curve and switch |

`onre-state` and `onre-market-stats` are singletons with a fixed address. The other three take the
account from the caller: one offer and one redemption offer exist per stablecoin, and a pair exists
only for a stablecoin with an instant swap. Each template's `llm_context` says how to find them.

Set `fetchBeforeUse: true` on the first override of an account, so the account is pulled from upstream
first. Leave it off on a later override of the same account: a fetch replaces the local account, so the
earlier override is lost.

## Number formats

| You'll see | It means | Example |
|---|---|---|
| `base_price`, `nav` | USD per ONyc, 9 decimals | `1174190756` = $1.174190756 |
| `apr`, `apy` | `1000000` = 100% | `104555` = 10.4555% |
| fees, `vault_target_bps`, `curve_peg_haircut_bps` | basis points | `25` = 0.25% |
| `curve_exponent_scaled`, `wall_sensitivity_scaled` | `10000` = 1.0 | `25000` = 2.5 |
| ONyc amounts | base units, 9 decimals | `5000000000` = 5 ONyc |

# How OnRe prices

The program keeps no quote that someone must republish. An offer holds up to ten pricing vectors,
and every mint, sell and quote computes the price from the Surfnet clock:

1. The active vector is the one with the latest non-zero `start_time` that is not after the clock.
2. The price is `base_price` grown by `apr`, compounded daily from `base_time`, and held for
   `price_fix_duration` seconds at the value of the end of the current step.

So nothing here needs a keep-alive, and time travel moves the price the way a day on mainnet does.

# Recipes

## Move the price

Write a new vector in slot 9, the way OnRe itself reprices by adding a vector. All five fields go
together:

```
template: onre-offer
vectors.9.start_time:         <Surfnet clock, unix seconds>
vectors.9.base_time:          <Surfnet clock, unix seconds>
vectors.9.base_price:         900000000      # $0.90
vectors.9.apr:                0              # hold the price; a live apr keeps the yield
vectors.9.price_fix_duration: 86400
```

A `base_time` after the clock fails every mint and sell with `NoActiveVector`. With a non-zero
`apr` the first price is already one step above `base_price`.

Each offer has its own vectors, so a price move for ONyc as a whole is one override per offer. The
main offer, named by the state account's `main_offer`, is the one the program publishes as NAV.

## Stop mints or sells

| Override | Effect |
|---|---|
| `onre-state` `is_killed: true` | every mint, quote and swap fails with `KillSwitchActivated` |
| `onre-offer` `disabled: 1` | that offer fails with `OfferDisabled` |
| `onre-redemption-offer` `disabled: 1` | sells against it fail with `RedemptionOfferDisabled` |
| `onre-prop-amm-pair` `enabled: false` | instant swaps on the pair fail with `PropAmmPairDisabled` |

## Stress an instant sell

A sell pays `value x (1 - haircut)` from the redemption vault. The haircut is
`curve_peg_haircut_bps x utilization ^ curve_exponent`, or the cadence haircut that grows with the
number of sells in the epoch when that one is larger. `utilization` is the sell's value over the
wall. The wall is the vault balance, lowered by the epoch's sell pressure and capped at
`vault_target_bps` of the published TVL.

The curve only bites when the sell is large against the wall: a sell of 0.1% of the wall pays
almost nothing whatever the curve says. Any of these makes a large sell worse:

- `onre-prop-amm-pair`: raise `curve_peg_haircut_bps` or `wall_sensitivity_scaled`, or lower
  `curve_exponent_scaled`.
- `onre-redemption-offer`: raise `fee_basis_points_prop_amm_sell`.
- `onre-market-stats`: lower `tvl`, which lowers the cap.
- `spl-token-account-balance` on the redemption vault, the stablecoin token account owned by
  `Df2s8BbohRw8rF8PSGGiaCNXPMgeiCU4thzarELbV8oF`: lower the balance.

## Publish a NAV for readers

`onre-market-stats` is the account integrations read for NAV, APY and TVL. The program rewrites all
of it from the main offer on every mint, swap and `refresh_market_stats`, so a value written here
lasts until the next OnRe transaction on the Surfnet. To change what OnRe itself trades at, move
the offer's price instead.

# Tests

The live tests load the deployed program and the USDG pair, and assert on what the program's own
`quote_swap_sell` and `quote_swap_buy` return after each override:

```
cargo test -p surfpool-core --features integration-tests tests::protocols::onre
```
