# Evidence

Research date 30 December 2026. Recheck anything over a year old before leaning on it.

## Solid
| Finding | Source |
|---|---|
| The steady profit from selling S&P 500 options largely disappeared after about 2012 | [Dew-Becker & Giglio 2026](https://dew-becker.org/documents/option_decline.pdf) |
| Small traders lost $2.1bn over 10-day horizons in Nov 2019-Jun 2021, mainly to wide quotes | [Bryzgalova et al. 2023](https://www.sikorskaya.net/files/Bryzgalova_Pavlova_Sikorskaya_2023.pdf) |
| Buying options before earnings lost retail traders 5-9% on average, 10-14% where a big earnings move was expected | [de Silva et al. 2026](https://www.timdesilva.me/files/papers/losing_optional.pdf) |
| Cheap "lottery" options lose heavily for buyers, yet sellers earn about nothing extra after quotes | [Boyer & Vorkink 2014](https://scholarsarchive.byu.edu/cgi/viewcontent.cgi?article=9830&context=facpub) |
| Selling far-out options makes results look skilled until the rare loss arrives | [Ingersoll et al. 2007](https://www.ivo-welch.org/research/journalcopy/ingersoll2007portfolio.pdf) |
| Quotes are tight in the top 10 stocks and big ETFs, and widened elsewhere in 2025 | [SEC staff 2026](https://www.sec.gov/files/roundtable-options-market-structure.pdf) |
| At the same strikes and expiry, a put spread and a call spread pointing the same way are nearly the same bet | [OIC](https://www.optionseducation.org/strategies/all-strategies/bull-put-spread-credit-put-spread) |

## Mixed or early
| Finding | Limits |
|---|---|
| Retail same-day S&P options, 2021-2023: buyers lost, sellers gained, condors won often but averaged −1.1% ([paper](https://wp.lancs.ac.uk/fofi2024/files/2024/04/FoFI-2024-146-Leander-Gayda.pdf)) | One period, no big crash |
| Protection over Fed and data releases costs more ([Fed](https://www.federalreserve.gov/econres/ifdp/the-price-of-macroeconomic-uncertainty-evidence-from-daily-options.htm)) | Price, not proven profit |
| Pre-earnings straddles gained 3.34% ([abstract](https://www.cambridge.org/core/journals/journal-of-financial-and-quantitative-analysis/article/abs/anticipating-uncertainty-straddles-around-earnings-announcements/7B34877AD5E06304BA3C55FBA3219FDD)) | Before costs, strongest in costly stocks |
| Earnings straddles lost about 8% over one day, 2000-2015 ([paper](https://research.vu.nl/ws/portalfiles/portal/108247883/Option_Pricing_of_Earnings_Announcement_Risks.pdf)) | Before small-account costs |
| Single-stock options now richer than index options ([preprint](https://papers.ssrn.com/sol3/papers.cfm?abstract_id=7361499)) | Abstract only, not peer reviewed |
| Dealer hedging moves index swings over minutes ([paper](https://www.jean-sebastienfontaine.com/papers/0dte-options-volatility.pdf)) | No proof small traders can use it |

## Income and protection
| Finding | Source |
|---|---|
| Covered calls are mostly ordinary share risk; the option premium adds a little, and lost upside takes much of it back | [Israelov & Nielsen 2015](https://www.aqr.com/-/media/AQR/Documents/Insights/Journal-Article/Covered-Calls-Uncovered.pdf) |
| Rolling 5% protective puts on the S&P 500: 7.6% a year against 10.6% for SPY, 1993-2026; worst fall −42% against −55% | [Cboe PPUT data](https://cdn.cboe.com/api/global/us_indices/daily_prices/PPUT_History.csv), our calculation |
| Calls sold against long-dated SPY calls won 86.3% of the time, 2007-2025. The whole strategy fell as much as 93.5% in a test that assumed forced selling | [Khan 2026, abstract only](https://papers.ssrn.com/sol3/papers.cfm?abstract_id=6170669) |

## Mostly marketing
"45 days, take 50%, exit at 21 days", 16 delta, "sell when IV rank is over 50", and "trade small, trade often". Each may be reasonable. None is independently proven to make money.

## Where sources disagree
| Question | Sides | What we do |
|---|---|---|
| Best expiry | [OptionKrafter](https://optionkrafter.com/blog/45-dte-rule), SPY 2013-2025, $5 wide: only 60 days made money after quotes, before commission. [MetisTrades](https://www.metistrades.com/blog/data-studies/spy-put-credit-spreads-2022-2026-delta), SPY 2022-2026: 7 days did best at $25 wide; at $5 wide only 142 of 600 versions made money at any expiry | Run short and long side by side |
| Taking profit early | Helped wide SPY condors ([MetisTrades](https://www.metistrades.com/blog/data-studies/spy-iron-condor-exits-profit-targets-stop)). Hurt $2-wide spreads with our fees [Model] | Hold by default, test 50% separately |
| Stop-losses | Popular advice says 1.5-2× the credit. Our model and MetisTrades' condor study found tight stops hurt | Size for the full loss, test stops separately |
| Four-leg trades | One report rejects them on a $400 account, another calls iron butterflies a good fit | $2 wide or more, and only when the credit clearly beats the fees |
| Trades needed | Common advice says 30-50. The statistics say hundreds for a small edge | 30 is a check-up, not proof |
| XSP or SPY | XSP halves fees and removes assignment. SPY quotes are tighter | Compare live, every time |

## Not known
- No study found tests a small account with retail fees and $1-2 wide spreads.
- Our crash and win-rate tables use estimated option prices, which ran about 4-16% above real quotes on the one night checked.
- Real fills at IBKR or moomoo MY on XSP and on spreads generally.
