# Trade log and scorecard

Two separate questions: **Does our estimate beat what option prices already say?** and **Do we keep more dollars than we lose after costs?** A good estimate can still be too expensive to trade. A good month can be a rising market.

## Records
**Real trades: `live`.** Record the broker's actual fill, fees and time, not the quote. Note the middle price when the order was sent: the gap shows what trading really costs.

**IBKR's paper account: `IBKR paper`.** Record the fill price and fees it reports. IBKR fills only from the best displayed price, limits some multi-leg orders and gives no penny fills on options, so its results are a guide.

**Ideas followed on quotes alone: `quote only`:**
- Use the live quote for the whole spread if available. Otherwise sold leg at the bid, bought leg at the ask, from the same moment.
- Look again about a minute later. No qualifying price means **no fill**; record the miss.
- Delayed quotes support a signal study, not proof of a fill. Mid prices are for comparison only.
- Closing works the same way, on the worse side. Never invent a missing exit or limit a bad quote to the strike width. A trade that couldn't be closed stays open and keeps counting towards the limits, until a later close or its confirmed settlement is recorded.
- Never assume a profit target or stop was hit between checks unless the broker filled it.
- Deduct fees for the actual exit: settlement and closing cost different amounts.

Never mix the three kinds in one total, average or win rate, even when the user quotes a combined figure: give each its own dollars won and lost, and lead with those, not the win rate. Only `live` results change the account value.

## Run setups side by side
- Same entry time, cost rules and expiry groups for all: same day, 1-6, 7-14, 15-60, 61-90 and over 90 days. For calendars, record both expiries.
- Always keep two controls: the trade option prices alone would pick, and doing nothing.
- Also follow rejected ideas, near misses and one random eligible trade. Otherwise we never learn what the filters cost us.
- If two setups choose the same trade, it is one result with two labels.

## Record
| When | Fields |
|---|---|
| Entry | Trade ID, record (`live`, `IBKR paper` or `quote only`), setup number, version of the rules, time (New York and local), quote source and age, underlying, legs, expiry, both sides' quotes, fill or miss, fees, maximum loss, maximum win, shares and cash set aside, wins to recover one loss, break-even win rate |
| Conditions | Trend, implied and actual volatility, near and later expiry volatility, events before exit, how many candidates were checked |
| Forecast | Win rate from option prices, win rate from history, average result estimate. Never edited afterwards |
| Exit | Date, quotes, reason, fees, net dollars, whether the plan was followed |
| Book | Total open worst case, combined crash loss, pot value, largest fall from peak |

Call a result a win only if net dollars are above zero. Trades opened the same week on similar names are roughly one piece of evidence.

## Reviews
| Finished trades per setup | Do |
|---|---|
| 30, over 10+ entry dates | Fix data problems. Give promising setups more trades |
| 60, over 20+ dates | Retire a setup whose average **and** result against the control are both negative for the second review running |
| 120, over 40+ dates | Keep, retire, or freeze its rules for a final test on new dates |

These reviews steer attention. They are not proof.

## How many trades prove something
Independent trades, 5% false-positive risk, 80% chance of spotting a real effect:

| Claim | Trades |
|---|---:|
| Wins 80%, against a 66.7% break-even | 72 |
| Wins 75% | 186 |
| Wins 72% | 469 |
| Averages +$8 a trade ($40 typical spread) | 155 |
| Averages +$4 | 619 |
| Averages +$2 | 2,474 |
| Beats its matched control by $4 ($20 spread) | 155 pairs |

Overlapping or similar trades count for less: three at a time with 0.6 correlation makes 300 trades worth about 136. So early results separate very good from very bad, not slightly good from lucky.

## Before trading bigger than normal
Small real trades inside the limits don't need this. Raising the limits, or calling a setup proven, does. When asked about going live, give both limits in dollars: the most one trade can lose, and the most everything open can lose together.
1. One setup with frozen rules, tested on dates after the freeze.
2. Positive average after real costs, with the likely range above zero, and still positive with $2-4 extra cost per trade.
3. Better than its control.
4. Estimates match results: trades called 75% win about 75%.
5. Open worst case never above 10% of the account, and a largest fall from peak agreed beforehand (suggestion: 15%). These are different measures. No broken fixed rules.
6. A challenge from a model made by another company, then the user's own decision.

Anything short of this is "not proven", which is different from "doesn't work".

## Faster than waiting: real past prices
Building a record takes months. Historical option quotes could test the same rules over years. ThetaData advertised a free year of end-of-day data and $40 a month for one-minute quotes (30 Dec 2026). Signing up needs the user's OK. Check coverage of XSP and expired contracts first. End-of-day data cannot test morning fills.

## Changing rules
Write the reason and expected effect first, tag the new version, and run old and new together. Don't restart a test until it passes. Keep losing versions in the record.
