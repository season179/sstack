# Broker, prices and timing

Checked 30 December 2026 unless noted.

## Timing
The market opens at 9:30am and closes at 4:00pm New York time. About 10:25am is a good time to enter. Give times in the trader's own timezone too.

- No firm rule for when quotes settle. Studies show most narrowing in the first 30-90 minutes. Avoid the first 15.
- Handle clock changes with `America/New_York`, and check holidays at https://www.cboe.com/about/hours/us-options

## IBKR
- **Spreads by account type:** a cash account allows same-expiry spreads only on European-style options such as XSP, and no calendar call spreads. A margin account needs $2,000 equity. https://www.interactivebrokers.com/support/faq/content/account-type-needed-trade-options-41550660 and https://www.interactivebrokers.com/support/faq/content/minimum-balance-required-trading-options-76143010
- **Quotes** are delayed without a paid data subscription. Never set a limit price from a delayed quote.
- **Fees:** $0.65 a contract ($0.50 if the option costs under $0.10, $0.25 under $0.05), minimum $1 per leg per order. So at least $4 for a two-leg round trip, plus small exchange charges that vary. The calculator's $5.65 estimate allows about $1.65 for those. The order preview is a closer estimate; the trade record shows what was charged. https://www.interactivebrokers.com/en/pricing/commissions-options.php
- **Spread orders:** choose a guaranteed combination, so the legs always fill together. An order for several spreads can still fill only some of them. A "Non-Guaranteed" one can leave a single leg open. https://www.interactivebrokers.com/support/faq/content/understanding-guaranteed-vs-non-guaranteed-1163250016
- **Check on the first order:** the account's option permission level, and that the ticket offers a guaranteed combination for that spread.
- **Paper account, for testing:** opens once the live account has a deposit and copies its permissions. Starts at $1,000,000 of play money, so track the real account size separately. "Limited combo trading" and no penny fills on US options, so results are a guide. https://www.interactivebrokers.com/support/faq/content/paper-account-60341604 and https://www.interactivebrokers.com/support/faq/content/limitations-paper-trading-account-35807733

## moomoo Malaysia
- **Fees, fixed plan, per leg:** platform $0.45 a contract, minimum $0.99; commission $0.20 a contract if the option costs over $0.10; about $0.22 in clearing charges; small charge on sales. Round trips: two legs $5.65, 1-2-1 butterfly $9.31, four legs $11.30. XSP held to settlement pays opening fees only. https://www.moomoo.com/my/support/topic9_271
- **Tiered plan** prints no minimum, which could make two legs about $3.89, yet the page says fixed is cheaper below 450 contracts. Check an order preview.
- **Live:** spreads, condors, butterflies, calendars, diagonals and custom combinations. Index options: SPX, VIX, XSP.
- **Paper account:** the only combinations are covered calls and covered puts, so it cannot test spreads. https://www.moomoo.com/my/support/topic9_200
- **Unconfirmed:** permission for spreads and XSP, and the smallest balance needed.
- **Expiry day:** moomoo MY rechecks margin, generally about an hour before the close, and may close or refuse positions. https://www.moomoo.com/my/support/topic9_257

## Prices
**With a moomoo account, use its official API first.**
- Contracts: `GET /api/v1.0/quote/{symbol}/option-chain` on `webapi.moomoo.com` (no SPX or NDX; XSP not confirmed). https://open.moomoo.com/api/quote/derivatives/option-chain
- Live bid and ask for a whole spread, up to 20 at a time: `POST /api/v1.0/quote/combo-option-quote`. https://open.moomoo.com/api/quote/derivatives/combo-option-quote
- Real-time US option quotes are free above HKD 20,000 in total assets, otherwise a paid add-on. https://open.moomoo.com/api/overview/api-authority
- Not tested by us. The quote call uses POST but places nothing. This skill needs quotes only, so never request trade or write scope.

Other sources, for checking by eye:
| Source | Good for | Limits |
|---|---|---|
| Nasdaq, Yahoo, Cboe and TradingView pages | Cross-checks. Yahoo and free TradingView are 15 minutes late | Their terms restrict automated collection, so don't build a daily job on them |
| OCC daily files | Past volume and open interest | No prices |
| ThetaData, Cboe DataShop | Historical quotes | Sign-up or payment needs the user's OK |

## Events
- **Earnings:** the company's investor page first. Record confirmed, estimated or unknown. Unknown is not "none".
- **Dividends:** company page. Nasdaq's calendar missed AT&T's 11 January 2027 date. Also project last year's dates.
- **Economy:** Fed https://www.federalreserve.gov/monetarypolicy/fomccalendars.htm · jobs and inflation https://www.bls.gov/schedule/2027/home.htm · GDP https://www.bea.gov/news/schedule

## Tax (not advice)
- **Where the trader lives:** rules differ, and frequent trading can count as business income. Check the local tax authority or an adviser.
- **US:** capital gains of a non-resident are generally not taxed; dividends generally lose 30%. W-8BEN records foreign status with the broker.
