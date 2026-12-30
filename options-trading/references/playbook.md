# Playbook: 16 setups

Evidence grades: **Mixed** = a real effect that shrinks or disappears after costs. **Weak** = early, thin or contradicted. No setup here is proven profitable on a small account, so the grade tells you how far to trust the idea, not whether it may be traded. Settings are starting points, not laws.

"Chance" below means the rough chance the sold option finishes in the money (delta is a quick stand-in, not the exact chance). Fees are the calculator's estimate, one contract per leg, open and close, for ordinary option prices.

Loss limits come from the trader's profile, or the defaults in `SKILL.md`. Dollar examples below use a $150 limit per trade, fees included: scale them to the account. Widths are starting points, so compare wider ones that still fit, such as a $3-wide debit spread.

## Pick by conditions
Check from the top. An event or halt comes before the trend.

| Conditions | Look first at | Also compare |
|---|---|---|
| Halt or pending takeover | Another name | |
| Earnings within 10 days | 10, 11 | another name |
| Fed, inflation or jobs release ahead | 7 | 1 with an expiry before the release |
| Rising or steady, options pricier than recent moves | 1 | 8 if a volatility spike has just calmed, 9 |
| Rising, options cheap | 2 | 4 |
| Falling | 3 | 6 |
| Going sideways, options pricey | 5 | 12 |
| Going sideways, options cheap | 4 | 2 |
| Strong view over many months | 16 | 2 with a later expiry |
| Owns 100 shares, wants income | 13 | |
| Owns shares, fears a fall | 15 | 3 on an index |
| Wants to own the shares, cheaper | 14 | |

"Pricier" means 30-day implied volatility above the last 20 days of actual movement. Use that gap rather than IV rank alone. One SPY study called +3 points rich and −3 cheap, and selling did worst when cheap.

## Time-tested

### 1. Bull put spread · Mixed · $5.65, or $2.83 on XSP held to the end
- **Idea:** sell a put, buy a lower one. Wins if the market rises, stays flat or slips a little.
- **Build:** XSP, SPY, QQQ or IWM. 30-60 days. Sold strike at 30-40% chance. $2 wide; $1 wide suffers most from fees. To fit $150, a $2-wide spread must collect at least $0.53 on XSP or about $0.57 on SPY.
- **Exit:** XSP: hold to settlement. ETFs: close at least one session before expiry. Test a 50% profit target as a separate version.
- **Modelled:** about 35 days, $2 wide, 40% chance: wins about 72%, +$52 / −$148, 2.8 wins to recover one loss.
- **Fails when:** a sell-off runs through both strikes. All index versions lose together.
- **Watch:** XSP avoids share delivery and halves fees, but its quotes were about 9 cents from mid on one night. That can cost more than it saves. Compare both on live quotes.

### 2. Near-the-money debit spread · Mixed · $5.65
- **Idea:** bull call spread: buy a call near the price, sell a higher one.
- **Build:** 30-60 days, $2-3 wide, pay 45-55% of the width.
- **Exit:** 50-75% of the maximum profit, or at least one session before expiry.
- **Why it matters:** held to full value, one loss costs about one win. Taking half the profit changes that to two or more wins, so use the real target in the maths. Win rate is nearer 50-55%.
- **Fails when:** the price goes nowhere, or you pay up when options are expensive.

### 3. Bearish spread · Weak on indexes · $5.65
- **Build:** bear put spread near the price, or bear call spread above it. Same sizes as 1 and 2.
- **Fails when:** a sharp rebound. SPY rose 10.5% on 9 April 2025.
- **Watch:** $2-wide bearish call spreads at 30% chance on the S&P 500 lost about $18 a trade in our 1990-2026 model, because markets tend to rise. Models that remove that rise make these look better than they were.

### 4. Calendar or diagonal · Mixed idea, weak small-account proof · $5.65 plus wider quotes
- **Calendar:** sell a near expiry, buy a later one at the same strike. Wins if the price stays near the strike.
- **Build:** stocks and ETFs only. Sell 7-30 days, buy about 30 days later. Debit about $143 or less, so fees still fit $150.
- **Diagonal:** same with different strikes, but the bought strike must be the better one (fixed rule 2). The wrong way round can lose the strike gap on top of the debit: selling a $20 call and buying a later $22 call for $20 can lose about $226. For calls, also keep the debit below the gap between strikes, or a big rally still loses.
- **Exit:** at 25-35% profit, always before the first expiry.
- **Watch:** sources disagree on whether the near expiry should be cheaper or dearer than the later one. Record both volatilities every time and let the results decide. Wide closing quotes can still make the exit worse than theory.

### 5. Iron condor or iron butterfly · Mixed at large size, weak at ours · $11.30
- **Idea:** sell a put spread and a call spread together. Wins if the price stays in a range.
- **Build:** 21-45 days, $2 wide or more. To fit $150, a $2-wide version must collect at least about $0.63. The butterfly sells both at the current price: smaller maximum loss, lower win rate. A $3-wide butterfly collecting $2 also fits.
- **Fails when:** costs. In a 2022-2026 SPY study only 11 of 600 condor versions with $5 wings made money, and ours are narrower. The call side has also lost money over time.
- **Use:** when the credit is unusually rich for the range, not by default.

### 6. Long call or put with a named catalyst · Weak · about $2.83
- **Build:** at or slightly in the money, 45-90 days, when options are cheap. Total cost within the loss limit.
- **Exit:** halfway to expiry, or when the catalyst has passed.
- **Fails when:** short-dated, far from the price, or bought before earnings: the best-documented way small traders lose.

## Recent (mostly 2022 onwards)

### 7. Event pricing around Fed and data releases · Weak, promising · $5.65
- **Idea:** daily expiries let you compare an expiry that includes the release with one just before it. Federal Reserve research finds protection over inflation, Fed, jobs and GDP dates costs more.
- **Build:** index put spread whose expiry includes the release, and a matching one that avoids it. Compare both and trade one at most.
- **Watch:** protection costing more does not mean selling it wins.

### 8. Short-dated index put spread, 5-7 days · Weak to mixed · $5.65, or $2.83 on XSP
- **Build:** after a volatility spike has started to calm, with options at least 3 points pricier than recent moves and no big release inside. $2 wide, 25-45% chance.
- **Evidence both ways:** a 2022-2026 SPY study's best version was 7 days, but $25 wide on a $23,599 account. A 2013-2025 study lost $4.35 a trade at 7 days before commission. Our model shows −$5 to −$7. None of them tested exactly these entry filters.
- **Same-day version:** XSP only, tagged separately, one small trade or paper until its own results say more. A 2021-2023 study found retail same-day traders lost overall: orders that paid a debit lost, orders that collected a credit gained. Published edges faded after daily expiries arrived in 2022.
- **Fails when:** one bad day. It has little time to recover: a $1-wide, 5-session version lost in all eight shocks we replayed.

### 9. Big-company put spread between earnings · Weak, promising · $5.65
- **Idea:** one 2026 preprint finds single-stock options have become richer than index options.
- **Build:** AAPL, MSFT, NVDA, AMZN, META, GOOGL, AVGO or TSLA, plus the bitcoin ETF IBIT as a separate test. 10-21 days, $2 wide or the nearest strikes available. No earnings before expiry. These have Monday and Wednesday expiries as well as Friday.
- **Fails when:** company news. Shares are delivered, so close early.

### 10. Pre-earnings run-up, sold before the report · Weak to mixed · $5.65
- **Idea:** option prices often climb into earnings. Buy a calendar or debit spread 3-7 days before and be out before the announcement.
- **Evidence:** straddles (a call and a put bought together) held the last 3 days before earnings gained 3.34% on average before costs, strongest in smaller, costlier stocks. Our spreads are a different trade, so this is a hint, not proof.
- **Exit:** the last session before the report. Confirm the date on the company's own investor page.

### 11. Earnings volatility drop, held through the report · Mixed effect, weak after costs · $5.65 to $11.30
- **Idea:** options before earnings price in a big move and lose that premium overnight.
- **Build:** condor or iron butterfly with $2 wings, sold strikes at or beyond the expected move for the condor. Or a calendar. The condor we modelled risks about $153, just over a $150 limit. The butterfly risked about $77.
- **Evidence:** buying one-day straddles across earnings lost about 8% on average (2000-2015). Our condor model runs from +$2, if options are 18% too dear, to −$12 at fair prices.
- **Fails when:** the gap. For big moves (over 3%), about 78% had happened by the opening bell, so no stop can help.

### 12. Broken-wing butterfly · Weak · about $9.31
- **Idea:** buy one, sell two, buy one, with one wing wider. Collecting more than the fees means no loss on the narrow side.
- **Build:** put version, 21-45 days, wings $1 and $2. With a $15 credit: about +$6 on the good side, about −$94 at worst. A $5 credit loses about $4 even on the good side. Two bought options cover the two sold, so it is not an open ratio trade.
- **Watch:** check that the broker's order ticket accepts it as one order.

## With shares, or for the long run
The calculator prices setup 16 only. For 13 to 15, use this check and the sums shown.

### Checking a position with shares
1. **Cover.** For each call sold: 100 ordinary shares owned, not already covering another call. For each put sold: the full strike × 100 in cash, set aside. A collar's put and call have the same expiry.
2. **Add up everything together:** shares, option money, and the fees for every order in the plan, opening and closing: about $1.41 a contract each time, or the broker's own fees if higher. Show today's price, a 40% crash, a 40% jump and the worst case.
3. **Limits.** Shares bought for the trade, and cash-secured puts, count in full against both limits. If that is over, say so in dollars: it is then a decision to buy shares, not an options trade inside the limits. For shares already owned, show the worst case before and after. A hedge may go ahead because it lowers the risk, but don't call what is left "within the limit" unless it is.
4. **No win rate or average** comes from the calculator here: say "no estimate".
5. **Getting out early.** With a put or collar, sell the shares and the put, and buy back any call, in the same order. Together they must bring at least the put strike plus closing fees. With a $19 put that is a little over $19.00 a share. If they can't, keep the whole position: the put still protects it until expiry. Never sell the shares while a sold call is open.
6. **If the shares are called away early from a collar,** the put is left over. Sell it before its expiry: exercised automatically, it would leave the account short 100 shares.

### 13. Covered call · Mixed · about $1.41, or $2.83 if bought back
- **Idea:** own 100 shares, sell a call above the price. The premium is income; the price is giving up any rise past the strike.
- **Build:** 21-45 days, strike at 20-30% chance and at a price worth selling at. Skip expiries with earnings inside unless selling the shares is fine.
- **Sums per 100 shares:** best = (strike − share price + premium) × 100. Worst = (share price − premium) × 100, if the shares go to zero. Example: shares at $20, $22 call sold for $0.42: best +$242, worst −$1,958, before fees.
- **Exit:** let the shares go, or buy the call back and sell a later one only if you would open it fresh. Rule 5 on dividends applies.
- **Evidence:** cuts swings, but the premium is mostly paid for with lost upside. Cboe's index of S&P 500 plus an at-the-money call has trailed plain shares in the long run.
- **Fails when:** the shares crash. The premium covers only the first small part. This is a share position: judge its size as one.

### 14. Cash-secured put, and the "wheel" · Mixed · about $1.41
- **Idea:** set aside the cash for 100 shares and sell a put below the price. Either keep the premium, or buy the shares cheaper. The wheel then sells covered calls on them (13).
- **Sums:** best = premium × 100. Worst = (strike − premium) × 100. Example: $18 put sold for $0.40: best +$40, worst −$1,760, before fees.
- **Build:** only on something worth owning anyway, 21-45 days, 20-30% chance.
- **Watch:** the worst case is nearly the whole share price, so it breaks a 3% limit on almost any share. Say that in dollars. A put spread (1) makes the same bet with a real cap. Use 14 only as a decision to buy shares.

### 15. Protective put or collar · Strong at capping the loss, costly over time · about $1.41 to $2.83
- **Protective put:** own 100 shares, buy a put. Worst from today = (share price − strike + put cost) × 100. All of the rise is kept, less the cost.
- **Collar:** also sell a call to pay for the put. Worst = (share price − put strike + net cost) × 100. Best = (call strike − share price − net cost) × 100. A credit is a negative cost.
- **Example:** shares at $20, $18 put costs $0.40, $22 call sells for $0.42. Put only: worst −$240. Collar: worst −$198, best +$202. All before fees.
- **Build:** 60-120 days, strike 5-10% below, renewed before the last month. Match one put to each 100 shares; with fewer shares, a small index put spread is a rough hedge that can miss.
- **Evidence:** S&P 500 shares with rolling 5% protective puts returned 7.6% a year from 1993 to 2026 against 10.6% for SPY, with a worst fall of −42% against −55%. The gap is history for one index version, not a fixed price, but permanent insurance is expensive. Use it for a known danger or a holding too big to lose. Selling some shares costs no premium.

### 16. Long-dated call (LEAPS) instead of shares · Mixed idea, large swings · about $2.83
- **Idea:** a call a year or more out moves much like the shares for a fraction of the cash, and can lose only what it cost.
- **Build:** 12 months or more, in the money (delta 0.70-0.80, which is not the same as its chance of finishing there), tight quotes. The whole cost counts as the maximum loss, so on a small account this means low-priced shares or a call spread with the same expiry.
- **Exit:** sell or replace it with 3-6 months left as a starting point, before time decay speeds up. Dividends go to shareholders, not call owners.
- **Selling calls against it** ("poor man's covered call") is a diagonal: setup 4 and fixed rule 2 apply. In one 2007-2025 SPY study the sold calls won 86% of the time, yet the whole strategy fell as much as 93.5% in a test that assumed forced selling.
- **Fails when:** a long slump. A 30% fall can take most of the cost.

## Context, not signals
- **Expected move:** price × implied volatility × √(days ÷ 365). Useful for placing strikes. Real markets exceed it more often than the formula suggests on extreme days.
- **Dealer gamma:** real effect on index swings over 10 to 60 minutes. Public charts guess which side dealers hold. Record it as a condition, don't trade it alone.
- **IV rank:** one old spike distorts it for a year. Prefer percentile plus implied minus actual volatility.
- **Unusual activity:** shows a trade happened, not whether it opened, closed or hedged something.

## Outside this playbook
- **Most $5-25 wide credit spreads:** a $5-wide one must collect about $3.57 to fit $150. Larger accounts can use them.
- **Multi-stock dispersion trades:** too many legs and fees.
- **High-yield option-income ETFs:** not options trades. The average dollar in YieldMax funds lost an estimated 11.2% a year from December 2022 to July 2025.
