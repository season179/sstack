# Risk

**[Model]** means estimated option prices on real index moves, not real option trades. Dollar limits below are for a $5,000 account: scale them.

## How a capped trade loses more than its cap
| What happens | Cost | Prevention |
|---|---|---|
| Held into expiry and only one leg is exercised | moomoo MY's own $2-wide example: $1,700 loss, $1,450 account deficit | Close stock and ETF trades at least a session early |
| Sold call exercised for the dividend | Last SPY dividend was $234 per 100 shares: a $66 cap becomes about $300 | Fixed rule 5 |
| Early assignment, then keeping the shares | 100 SPY shares are about $73,858. The notice usually arrives after that day's exercise window has closed | Act on the notice at once. Sell the shares and the bought put together for at least the put's strike. Example: assigned at 262 holding the 260 put, selling both for a combined 259.85 loses $215, not $200. If you can't get 260, ask the broker about exercising the put. **With four legs, add the cost of closing the other pair:** 260.00 for the shares and put, less 0.50 to close the call side, is only 259.50, which loses $250 before the credit, not $200. **A 1-2-1 butterfly** can have just one of its two sold options assigned, so check how many the notice covers. Then add up the whole position: money received or paid so far, plus what closing everything left would bring or cost, must be no worse than the maximum loss. XSP cannot be assigned early |
| Calendar or diagonal with the worse strike bought | The strike gap on top of the debit: about $226 on a $20 debit | Fixed rule 2 |
| One leg fills without the other | One sold leg can move about $33 in five minutes [Model] | One order. On IBKR it must be a guaranteed combination ([IBKR](https://www.interactivebrokers.com/support/faq/content/understanding-guaranteed-vs-non-guaranteed-1163250016)) |
| Closing at whatever the market offers | Among 16,523 deep spreads in one snapshot, crossing the quotes cost more than the full width in 68% | Limit order, never above the width. If it doesn't fill, follow the steps below |
| Closing fees higher than opening fees | Up to $1-2 on a cheap spread or after a big move | The calculator reserves an estimate, which can be about $1 short after a move beyond 40%. An order that fills over two days pays the minimum fees twice, about $2 more, so use day orders |
| Broker steps in | moomoo MY may close or refuse exercise, generally from about an hour before the close on expiry day, sometimes earlier | Be out before expiry day |
| Halt or takeover | Trading stops; automatic exercise may be switched off | Avoid names with a pending deal, ruling or delisting |
| Near leg of a calendar expires | Margin call possible | Close both legs first |

A normal gap through both strikes does **not** break the cap. It costs up to the full stated loss.

## When the exit doesn't fill
For a stock or ETF trade that must be closed by the session before expiry:
1. Start early that day, near the live middle price, and move towards `neverPayMoreToClose` in steps.
2. Still open an hour before the close: call the broker. Ask what it will do with **every** leg at expiry, and by when it needs exercise instructions.
3. Close every leg together, or none. No single leg is a safe shortcut:
   - Closing only the bought leg uncovers the sold one.
   - Buying back only the sold leg leaves the bought option, which can be exercised automatically at expiry. A put would then leave the account short 100 shares per contract, and a call would buy 100. Example: a 265/263 put spread sold for $63, the 265 bought back for $90. IWM ends at 262, the 263 put is exercised and the short shares cost 267 to buy back: a $427 loss, not $143.
   - With four legs, the other pair can still lose its full width as well.
   - If the broker closes a leg anyway: cancel the old order, confirm what actually filled, then add the money already spent to the most the legs left can still lose. Agree a close or an exercise decision for each of them before the cut-off.
4. Log it as still open, at its full worst case, until a later close or the settlement is confirmed. Say the amount: "still open, with $143 at risk, until it closes or settles". A failed exit is a result worth recording: it tells us the setup is hard to leave.

## What real shocks did [Model]
Bullish put spreads, about 35 days, opened at the last close before each fall. Per position, today's index level.

| Shock | $1 wide, 40% chance | $2 wide, 40% | $2 wide, 50% | $2 wide, 20% |
|---|---:|---:|---:|---:|
| Oct 2008 | −72 | −139 | −119 | −175 |
| Aug 2015 | −75 | −145 | −126 | −180 |
| Feb 2018 | −75 | −146 | −127 | −180 |
| Dec 2018 | −74 | −144 | −125 | −179 |
| Covid 2020 | −75 | −145 | −126 | −179 |
| Aug 2024 | +26 | +56 | +75 | +21 |
| Apr 2025 | +26 | +57 | +77 | +22 |
| Nov 2026 | −74 | −144 | −125 | −179 |

- Assume the full loss in a crash. The two winners recovered before expiry; a $1-wide, 5-session version lost in all eight.
- The $2-wide, 20%-chance version risks about $180, so it is over the $150 limit.
- SPY, QQQ and IWM together are one bet: three $2-wide spreads lost about $470-510 in four of these shocks, about the whole $500 limit.
- Bearish trades have their own shock: $2-wide call spreads opened at the 2020, 2025 and 2026 lows lost about $119-123.

## Three risk levels
29 December 2026 prices, SPY quotes standing in for XSP held to settlement, filled 3 cents worse than mid, $2.83 fee.

| | Steady | Balanced | Bolder |
|---|---|---|---|
| Sold strike / width | 40% / $1 | 40% / $2 | 50% / $2 |
| Win / maximum loss | +22 / −78 | +52 / −148 | +71 / −129 |
| Wins to recover one loss | 3.5 | 2.8 | 1.8 |
| Win rate needed | 78% | 74% | 64% |
| Win rate modelled since 1990 / 2010 / 2022 | 72 / 75 / 69% | 72 / 76 / 69% | 63 / 68 / 61% |
| $5,000 account after a crash, one position | $4,922 | $4,852 | $4,871 |
| Positions that fit in $500 | 6 | 3 | 3 |
| Average per trade [Model] | −2.0 | +1.9 | +2.2 |
| Same, credits cut 8% to match real quotes | −4.6 | −3.1 | −4.3 |
| Same, filled 9 cents worse than mid (XSP that night) | −8.0 | −4.1 | −3.8 |
| 3 losses in a row within 50 trades | 57% | 55% | 83% |

Averages sit around zero or below. These levels control risk; they do not promise profit. **So a plain put spread on an ordinary day fails rule 2. It needs a reason, such as unusually pricey options.** A 20%-chance version wins about 90%, but one loss erases 8 to 10 wins.

## Why win rate is only a tie-breaker
- Break-even win rate is about maximum loss ÷ (maximum loss + win), when every trade ends in one of those two results. "One loss costs at most 2 wins" means 66.7% or lower.
- At fair prices a 72% win rate comes with losing about 2.6 wins at a time, and 90% with 9. Explain it as selling insurance: small premiums most months, a big claim now and then, and the safer the bet the smaller the premium. With $100 at stake, before fees:

| Win rate | Win / lose | Over 100 trades | Wins lost per loss | After fees if closed, 2 legs / 4 legs (moomoo) |
|---|---|---|---:|---|
| 72% | $28 / $72 | 72 × $28 = $2,016 won, 28 × $72 = $2,016 lost | 72 ÷ 28 = 2.6 | −$565 / −$1,130 |
| 90% | $10 / $90 | 90 × $10 = $900 won, 10 × $90 = $900 lost | 90 ÷ 10 = 9 | −$565 / −$1,130 |

  Both end at zero before fees. When wins and losses are fixed amounts like these, profit needs winning more often than the price implies.
- **Always show the fee line in dollars, by number of legs**, not just "negative after fees". Cash-settled index options (XSP, SPX) held to the end have no closing order, so they pay to open only:

| One trade | Open and close | Held to cash settlement | Share of a $50 win, closed / settled |
|---|---:|---:|---:|
| 2 legs, moomoo | $5.65 | $2.83 | 11% / 6% |
| 4 legs, moomoo | $11.30 | $5.65 | 23% / 11% |
| 2 legs, IBKR minimum, before exchange charges | $4 | $2 | 8% / 4% |
| 4 legs, IBKR minimum, before exchange charges | $8 | $4 | 16% / 8% |

  An example where every trade ends in the full win or the full loss is held to the end, so use the settled figures for XSP and SPX. Write the fee line like this, for IBKR and held to settlement: "Four legs, so $4 a trade at least: 8% of every $50 win, −$400 over 100 trades".
- So 72% wins with a 2-win limit needs a real advantage of roughly 8-17 points over mid prices at $1-2 widths. History shows about 4 since 1990 and 7 since 2010 [Model].
- Rank by average result after costs, divided by maximum loss. Win rate only separates near-equals.

## What the account size changes
One full loss on a Balanced trade ($148) as a share of the whole account:

| Account | One full loss |
|---|---:|
| $400 | 37% |
| $2,000 | 7% |
| $3,000 | 5% |
| **$5,000** | **3%** |

Three full losses in a row cost $444, about 9%. IBKR margin accounts, needed there for ETF spreads, require $2,000, so $5,000 clears that, though IBKR still has to approve the permissions. As the account falls, the limits fall with it.

## Exits
| Setting, about 35 days, $2 wide, 30% chance [Model] | Win rate | Average |
|---|---:|---:|
| Hold XSP to settlement | 81% | +$2.0 |
| Close the day before expiry (ETFs) | 77% | −$4.5 |
| Take half the credit as profit | 87% | −$7.3 |
| Stop at 1× the credit | 61% | −$2.5 |
| Stop at 2× the credit | 74% | −$1.3 |

- Default: size for the full loss, no price stop. Test stops and profit targets as separate versions.
- In this model, early profit-taking raised the win rate and lowered the average. Studies with wide strikes and low fees found the opposite, so it depends on cost.
- A stop is a trigger, not a guaranteed price. SPY has opened at least 2% lower 84 times since 1993; the worst was −10.4%.

## Losing streaks (if trades were independent; real losses cluster)
| Win rate | 3 in a row within 20 trades | Within 50 |
|---|---:|---:|
| 60% | 56% | 89% |
| 70% | 31% | 62% |
| 80% | 11% | 27% |
| 90% | 2% | 4% |

## Crash hedge
Not worth buying separately at this size: about $33 for 59 days, or roughly $204 a year (4% of the account) if renewed. The bought leg is already the crash protection. Holding one position fewer is the cheap hedge.
