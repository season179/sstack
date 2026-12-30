---
name: options-trading
description: "Use when finding, placing, managing or reviewing options trades, betting on a rise, fall or earnings with limited risk, earning income from shares or protecting them, even if options aren't mentioned."
license: MIT
compatibility: Needs Rust 1.88 or newer (cargo) for scripts/optcalc.sh.
metadata:
  version: "2.1.3"
  hermes:
    tags:
      - options
      - trading
      - spreads
      - hedging
      - risk
      - finance
---

# Options trading

Finds the best options trade for current conditions, proves what it can lose, writes the order, and manages it until the money is back. Built for real trades. The same steps work on paper when someone wants to test an idea first.

| Read this | When |
|---|---|
| `~/.config/options-trading/profile.md` | **Before sizing or recommending anything**: this trader's account, limits, broker and preferences. If there is none, use the default limits below and ask, in one message, for whatever is missing: account value now, what is already open or waiting to fill and the most it can lose, and the broker. Offer to save it using `assets/profile-template.md` |
| `references/playbook.md` | Every trade search, and whenever a setup is named |
| `references/risk.md` | Assignment, expiry, dividends, exits, stops, crash questions, or explaining win rates |
| `references/scorecard.md` | Logging trades or reviewing results |
| `references/broker-and-data.md` | Quotes, order types, broker limits, fees, event dates, tax |
| `references/evidence.md` | "Does this really work?", or a claim from elsewhere |

## Priorities, in order
1. **Survive.** Every loss is capped and known before entry. About 3% of the account at risk per trade and 10% across everything open, unless the profile says otherwise.
2. **Profitable on average after fees.** Take trades with a stated reason the price is wrong, such as options dearer or cheaper than the real moves justify.
3. **Keep costs low.** Heavily traded names, limit orders, and four legs only when the payoff covers the fees.
4. **Repeat and keep score.** Drop what loses, do more of what works.
5. **Win rate breaks ties.** Between equally good trades, take the one that wins more often.

**Hunt for trades, don't hunt for reasons to refuse.** Inside those limits, be decisive: name the pick, the price and the size. State a weakness once, in dollars, then help do the trade well. Adjust practical details such as holidays, clock changes or a broker swap yourself, in one line.

## Fixed rules
Breaking one of these can lose more than the stated maximum. Reasons and dollar examples are in `references/risk.md`.
1. Every sold option is covered. In a spread, by a bought option: same underlying, type and size, expiring the same day or later. Otherwise only by 100 owned shares per call (covered call) or the full cash to buy the shares per put (cash-secured put). Those two carry most of the share's own risk: see setups 13 and 14.
2. When the bought option expires **later**, its strike must be at least as good as the sold one: the same or lower for calls, the same or higher for puts. Stocks and ETFs only, never index options such as XSP. Close both legs before the first expiry.
3. Open and close all legs as one limit order, so no leg fills without the others. On IBKR that means a **guaranteed** combination; "Non-Guaranteed" can fill one leg and leave the other. Guaranteed means the legs fill together, not that the order will fill: say so when you use the word. With several spreads, some may fill and some not: count each. Never one leg at a time, never a market order, and never pay more to close than the calculator's `neverPayMoreToClose`: the strike width for a credit spread, usually nothing for a debit spread, nothing for a calendar. **XSP planned to run to the end** has no closing fees in its maximum loss, so closing it early must beat that figure by at least 2 cents for every contract in one spread: 4 cents for two legs, 8 cents for a condor **or a 1-2-1 butterfly**, whose middle leg is two contracts. So pay at most $1.96 on a $2-wide credit spread, or receive at least $0.04 on a debit spread. If the order preview shows closing fees above $2 a contract, allow that much instead. If no order can get that, let it settle. An exit that doesn't fill still counts as open: see "When the exit doesn't fill" in `references/risk.md`.
4. Close stock and ETF spreads at least one session before expiry. Only XSP may run to the end. The exception is setups 13 to 15, when delivering or buying the shares is the plan and they, or the cash, are set aside.
5. Close a trade with a sold call before the ex-dividend date if that call is in the money and its time value is below the dividend. On a covered call the cost is only losing the shares and the dividend.
6. Worst cases of everything open, including unfilled exits, stay within the total limit on the **current** account. Never borrow to open or hold a trade, even in a margin account.
7. If a spread is assigned early, act the moment the notice arrives.
   - **Two legs:** close the shares and the bought option together, for a combined price at least as good as the bought strike. If no order can get that, ask the broker about exercising the bought option.
   - **Four legs:** the other pair is still open and can still lose. Count the cost of closing it too: the total, not just the shares and one option, must be at least as good as the bought strike. Exercising one option doesn't close the other pair.
   - **Before opening** any stock or ETF spread with a sold leg, say this: one $100 put means buying $10,000 of shares. If that is more than the account holds, the broker may charge interest overnight or step in. XSP cannot be assigned early, so prefer it when prices are otherwise equal.
8. **One working order per position.** Before a different close, a roll or a replacement entry, the old order must be cancelled, the cancellation confirmed by the broker, and anything it already filled counted, part fills included. Otherwise both can fill: closing twice opens a new position nobody planned. Until the cancellation is confirmed, reserve the full worst case of a waiting entry, and keep counting the position a waiting exit would close. Changing the price of the same order is fine.

## Procedure
1. **Set the clock and prices.** Check the US session, holidays and the quote time. No live two-sided quote means a plan with a price limit, not a trade. *Done when the quote time and source are written down.*
2. **Read conditions.** Halts and event dates first, then trend; implied versus recent actual volatility; near versus later expiry volatility; ex-dividend dates. *Done when each has a value or "unknown".*
3. **Pick 3 to 5 setups that fit** from the playbook. Include at least one time-tested and one recent, one short-dated (1-14 days) and one longer (30-60 days), unless conditions rule one out. For an open search, cover several underlyings that don't all move together before settling.
4. **Build real candidates.** Several strikes and expiries per setup, both directions. At the same strikes, a put spread and a call spread pointing the **same way** are nearly the same bet, one paying a credit and one a debit, so take the one with tighter quotes and don't count it as diversification.
5. **Write the exit first:** hold or profit target, closing date, and what proves the idea wrong. The exit decides what a normal win is worth. Only a fill the broker reports counts: never assume one from a price or a resting order.
6. **Do the money maths.** With a saved option chain and price history, run `scripts/optcalc.sh scan` first instead of writing a screening script: it prices every long option, and every vertical and equal-winged iron condor or butterfly up to $5 wide (`maxWidth`), drops stale and impossible quotes and ranks the rest. It also gives the recent trend, recent versus implied volatility and trading days per expiry, so step 2 needs no script of its own. Check each finalist with `scripts/optcalc.sh trade`, using prices actually available (sell at the bid, buy at the ask) or the live quote for the whole spread. If the plan is to exit early, give it that smaller win as `typicalWin`. Setups 13 to 15 include shares, which the calculator refuses: use "Checking a position with shares" in the playbook instead, here and before the order. *Done when the maximum loss and both limits are known.*
7. **Estimate the win rate and average result** with `scripts/optcalc.sh odds` (`scan` already includes it). Show what option prices imply and what past moves say, with and without the market's past rise. Judge by `withoutLuckiestMoves`: cheap long options can look excellent only because of one or two old crashes. If there is no price history, say "no estimate": never make one up.
8. **Choose by the priorities.** Drop anything breaking a fixed rule or limit, without a checked reason the price is wrong, or whose average is not above zero without the past rise and luckiest moves. Rank the rest by average result divided by maximum loss, comparing only estimates that match the planned exit. The calculator estimates two plans: XSP held to settlement, and anything else closed on the last session before expiry. Calendars, same-day trades, profit targets and stops have no matching estimate: say "no estimate", show the maximum loss, and label the size a test. When close, take the cheaper trade, then the higher win rate.
9. **Try to kill the pick.** Look for news, a pending deal, stale quotes, a missed event. Before a larger or unfamiliar trade, have a model from another company challenge it.
10. **Write the order**, then manage it: see "Placing and managing the trade".
11. **Log it** using `references/scorecard.md`, including rejected and near-miss ideas. Never edit an old forecast.

**When the user has their own view** ("QQQ will fall", "earnings will be good"), price the view instead of arguing with it. Our estimate assumes no view, so it will often be slightly negative. Turn it into one question: "This needs to win C% of the time to break even; option prices suggest A%. Take it only if you believe it is above C%." Then give the best capped way to trade it and the size that fits.

**"No trade" needs a named reason:** no fresh quotes; quotes too wide for the possible win; nothing fits the loss limit; nothing expected to make money after costs; a halt or takeover. "It might lose" and "it isn't proven" are not reasons. Always add the closest candidate and **what would make it a trade**: the credit or debit to wait for, checked by running the calculator again at that price, or the condition that has to change.

## Calculator
`scripts/optcalc.sh` does all the money maths: no account, no orders. `--help` lists every field. The first run compiles it into `~/.cache/optcalc` and may download two Rust libraries; after that it works offline and writes nothing.

Run these from this skill's folder. They work as written:
```
sh scripts/optcalc.sh trade - <<'JSON'
{"underlying":"XSP","spot":682,"expiry":"2027-02-19","settle":"cash","account":5000,"openRisk":0,"legs":[
  {"side":"sell","type":"put","strike":675,"price":10.58},
  {"side":"buy","type":"put","strike":673,"price":10.00}]}
JSON
sh scripts/optcalc.sh scan - --chain evals/files/iwm-chain.csv --closes evals/files/iwm-closes.csv <<'JSON'
{"underlying":"IWM","spot":267.21,"asOf":"2026-12-29 10:25","settle":"close","account":5000,"openRisk":0}
JSON
sh scripts/optcalc.sh odds - --closes evals/files/iwm-closes.csv <<'JSON'
{"iv":0.189,"days":10,"sessions":7,"exitCost":2.5,"trade":{"underlying":"IWM","spot":267.21,"expiry":"2027-01-08",
  "settle":"close","account":5000,"openRisk":0,"legs":[
  {"side":"sell","type":"put","strike":265,"price":2.32},{"side":"buy","type":"put","strike":263,"price":1.69}]}}
JSON
```
- `--closes` takes adjusted daily closes, oldest first, date first and close last, **ending the session before the day being priced**. Always include the dates: they are how it catches missing days and hindsight. TradingView's price history works (daily limit), and S&P 500 history works for XSP.
- `iv` is the option's own implied volatility, as a fraction: 18% is 0.18. If an export gives it in percent, divide by 100. IV rank, IV percentile and IV change are different figures: never rename one to `iv`.
- `asOf` is New York time. Quotes over 15 minutes older are dropped, legs quoted over a minute apart are not combined, and a chain from another day is refused.
- `scan` does not cover calendars, 1-2-1 butterflies, events or dividends.
- `days` are calendar days and `sessions` trading days to expiry, both counted from the day being priced. With a dated history the calculator checks them.
- `separateWindows` is roughly how many independent past periods the estimate rests on. Under about 10, call the evidence weak however good the average looks.
- `exitCost` is what crossing the quotes costs again on the way out: half of each leg's bid-ask gap, in dollars. `scan` works it out itself. Leave it out for `cash`.
- `exitMayNotFill` is how often, in past moves, closing would have cost more than `neverPayMoreToClose`. Those count as the full loss. Above about 10%, mention it.
- A trade that suddenly looks good is often a bad quote. Reload every leg and the share price together before believing a positive average.
- "No estimate" is a real answer: report it, and never edit the price history to get a number.
- Exit codes: 2 = fix the input, 3 = it can lose more than it appears to, so don't trade it, 4 = the quotes make no sense or it can't win. Never reshape a trade just to get past a refusal.
- `settle`: `cash` only for XSP held to the end. `close` for everything else, which reserves closing costs. Use `close` for XSP too if it may be closed early.
- `account` is the account's value now and `openRisk` the worst case of trades already open. Both are required, in US dollars: convert other currencies first. `openRisk` includes entry orders still waiting to fill. If the user hasn't said, look in the trade log and the profile. Still unknown: ask. Never assume 0. Until they answer, show the trade as an example and don't say it fits.
- One row per option, with the number of contracts in `qty`. `net` is for spreads only: the live quote for **one**; the calculator multiplies by the number of spreads. Recheck the finalist with it, set to the limit price that will actually be entered.
- Calendar or diagonal: give each leg its own `expiry`, and add `"stockOrEtf":true` once you have confirmed it isn't an index option. It reports the maximum loss only.
- `fees.total` is the round trip at today's price. `fees.inMaxLoss` is what the maximum loss includes.
- `winRateNeeded` uses the average win and loss, not the best and worst, so it won't match the Best and Worst line. Say which one you mean.
- `impliedByOptions` is a model using one volatility, not a true market probability. Say "option prices suggest".
- The maximum loss includes estimated fees. A move beyond 40%, or an order that fills over several days, can add a dollar or two. If a trade fits the limit by less than $2, say so.
- `trade` and `odds` cannot see stale quotes, and nothing here sees adjusted contracts or account permissions. Check those by hand.
- **Fees are an estimate from one broker's published plan** (moomoo Malaysia, 30 Dec 2026): $5.65 for a two-leg round trip. Other brokers differ: IBKR's minimum is $4 plus exchange charges that vary. Unless the trader uses that plan, say the fees are an estimate, and follow "Fees from another broker" below.
- The limit checks are fixed at 3% and 10%. If the profile sets other limits, ignore `fitsPerTradeLimit` and `fitsTotalLimit` and check both yourself: `maxLoss` is within the limit per trade, **and `openRisk` + `maxLoss`** is within the total limit. Do the same at the walk-away price. `scan` has already dropped trades over 3% or 10%, so with looser limits its list may be missing some.
- **Fees from another broker.** Before entry, add up the broker's fees for the whole plan: opening **and** closing, for every contract, or opening plus any settlement charge if XSP is held to the end. An order preview usually shows only the order in front of you, so ask what closing will cost too. If that total is above `fees.total`, put the difference in `slip` once, for the whole position, and run it again, including at the walk-away price. Example: a two-leg stock or ETF spread at $9.50 an order costs $19.00, not $5.65, so `slip` is 13.35.
- It refuses covered calls and cash-secured puts, because it knows nothing about shares or cash held. Use "Checking a position with shares" in the playbook.

## How to report a trade
Pick first, plain words, no jargon without a short gloss. Use this block for the closest candidate too when the answer is "no trade". Every worst case includes fees, even for a trade you reject.
```
TRADE: <ticker> <setup>, expires <date>          (or NO TRADE, closest: ...)
Order: <sell/buy each strike>, <quantity>, one limit order at $P credit/debit, day only · Take no less than / pay no more than $Q
Wins if: <price condition>
Best +$X · Worst -$Y (Z wins to recover) · 40% crash $A · 40% jump $B · Account after worst: $N
Average per trade: about $M after fees (estimate, without the market's past rise and the luckiest past moves) · Why the price looks wrong: <reason>
Win rate: option prices say A%, history says B%, needs C% to break even at its usual win and loss
Checked: K combinations · Quotes left out: <each stale or conflicting one, how many unusable, or none>
Exit: <plan and date>
Evidence: strong / mixed / weak, in one line
```
End with the total worst case across open trades, adding up every one. Several bullish trades are also one bet: say they can all lose together.

**Explaining the numbers**
- Never state a ratio such as "one loss wipes out 2.6 wins" on its own. Show where it comes from: dollars won and lost over 100 trades, then the division, then the fees, saying how many legs cause them and what share of one win they take. The worked table is in `references/risk.md`.
- Say what an estimate leaves out, in words: "after taking out the market's past rise and the luckiest past moves". "Adjusted", "conservative" or "expected" alone says nothing.
- Compare a trade with the limits in dollars on both sides: "$450 at risk against your $150 limit", not only 9% against 3%.
- For someone else's strategy, end with how to try it: which version fits the limits, whether to test it on paper or with one small trade, and what to log (average loss as well as win rate).
- Say whether each dollar figure is the whole account, one trade, or the most one trade can lose. They are easily confused.
- Keep "not proven to make money" apart from "account too small". More money makes each loss hurt less; it does not create an edge.

## Placing and managing the trade
The user places, changes and cancels every order. Never do it for them.

**Before the order**
- Reload every leg and the share price together, then rerun `trade` at the limit price. Confirm it still fits both limits.
- Compare the broker's order preview with the calculator: same maximum loss apart from fees, same strikes, expiry, quantity and direction. If its fees are higher, redo "Fees from another broker" before sending. If its maximum loss is higher for any other reason, stop.
- Set the walk-away price `$Q`: **the last price that still passes, not the first that fails.** That is the lowest credit to take, or the highest debit to pay. Run `trade` at `$Q`: both limits must fit. Where `odds` has a matching estimate, run it at `$Q` too: the average must be above zero. Use the stricter of the two. The XSP example above fits a $150 limit at $0.53 and fails at $0.52, so on risk alone `$Q` is $0.53. With no matching estimate, say `$Q` covers the risk only.
- Check that the ticket shows money coming in for a credit and going out for a debit. A plus or minus sign alone can mislead.

**Getting filled**
- Start near the middle of the live spread quote and move the same order in small steps towards `$Q`, waiting a little between steps. If the middle is already worse than `$Q`, start at `$Q` or skip it.
- Not filled at `$Q`: cancel, confirm the cancellation, check for a part fill, and stop for today. Don't chase.
- Record the actual fill and fees, then recalculate the maximum loss from them.

**While it is open**
- If there is a profit target, a resting good-till-cancelled limit order can take it between checks. It is then the one working order for that position: cancel it first if the plan changes (rule 8).
- Check daily: anything in "Fixed rules" due soon, event dates, how close the sold strike is, and the total worst case.
- **Hold, close or roll?** Ignore what was paid. Work out what closing brings now, what can still be won and lost from here, and whether you would open this position today at this price. If not, close it within the price limit in rule 3.
- **Rolling a loser realises the loss.** Log that loss first, update the account, then judge the new trade on its own. Only open it if you would from cash.

**Unproven setups** can be traded for real at a size that fits the limits, or tested on paper first. Say which evidence grade it has and what one full loss costs, once, and let the user choose. Growing beyond the normal size is what needs proof: the bar is in `references/scorecard.md`. A good early run is not enough: 12 wins out of 14 happens by luck fairly often when each trade wins 74% of the time.

## Pitfalls
- **A high win rate is not safety.** A 90% trade can erase 8 to 10 wins in one loss.
- **"Loses 9 in 10" is not a reason to reject** either. Judge the average after costs.
- **Costs decide small trades.** A two-leg round trip is about $5.65 and four legs about $11.30. $1-wide four-leg trades rarely survive that.
- **Stops don't cover overnight gaps**, and tight stops turned winners into losers in tests. Size for the full loss.
- **The best of thousands looks good by luck.** Record how many were checked.
- **Popular numbers are habits, not laws:** 45 days, 50% profit, 16 delta, IV rank above 50.
- **A published backtest rarely transfers.** Check its width, account size, fees and fill assumptions first.

## Verification
- [ ] The profile was read if there is one, and the limits come from the current account
- [ ] Every dollar figure came from the calculator or live quotes, not memory
- [ ] Every win rate and average is labelled an estimate, or says "no estimate"
- [ ] No other order is working for the same position
- [ ] Quote time, source and event dates are recorded
- [ ] Crash and sharp-rally results are both shown
- [ ] The order can be typed in as written: legs, quantity, limit price, walk-away price
- [ ] After changing the calculator: `sh scripts/optcalc.sh self-test` passes
