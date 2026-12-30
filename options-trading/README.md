# Options trading skill

An [Agent Skill](https://agentskills.io) that helps an AI agent find, price, size and manage options trades on US stocks, ETFs and indexes. It comes with an offline calculator that works out the worst case, including estimated fees, before you trade.

**It never places an order.** You do that yourself, with your broker.

## What it does
- Covers 16 setups, from spreads, condors and calendars to covered calls, protective puts and long-dated calls. Each one says how strong its evidence is.
- Shows the most a trade can lose and, where they can be worked out, the best case, the break-even win rate and what a 40% crash or jump would do.
- Estimates the win rate and average result from past price moves, or says "no estimate" when it can't.
- Writes an order you can type in, with a walk-away price.
- Explains when to hold, close or roll, and what to do if you are assigned shares or an exit won't fill.
- Keeps a trade log, so you can see what is really making money.

By default it risks about 3% of the account on one trade and 10% across everything open.

## Install
You need Rust 1.88 or newer. On a Mac: `brew install rust`.

In Claude Code:
```
/plugin marketplace add season179/sstack
/plugin install options-trading@sstack
```
For another agent, copy this `options-trading` folder into the place it looks for skills, and keep the folder name.

To check that the calculator works, run this from the `options-trading` folder:
```sh
sh scripts/optcalc.sh self-test
```
The first run may download two Rust libraries and what they depend on. After that the calculator works offline.

## Your settings
Optional, but it saves repeating yourself. Ask your agent to "set up my options trading profile", or run this from the `options-trading` folder:
```sh
mkdir -p ~/.config/options-trading
cp -n assets/profile-template.md ~/.config/options-trading/profile.md
```
Fill in your account value in US dollars, the most your open trades can lose, your limits and your broker. Keep the first two up to date. The file stays outside this folder, so it won't be committed by accident. Never put passwords, keys or account numbers in it.

The calculator's own limit checks are fixed at 3% and 10%. If you choose other limits, check two things yourself:
- `maxLoss` is within your limit for one trade.
- `maxLoss` **plus the most your open trades and waiting orders can lose** is within your total limit.

## Check the fees for your broker
**The calculator's fees are estimates based on moomoo Malaysia's fixed plan, checked on 30 December 2026.** Opening and closing one contract per leg costs about $5.65 for two legs and $11.30 for four.

Your broker will charge something different, and small trades are sensitive to it. Before you open a trade, add up what your broker charges to **open and close** it. An order preview usually shows only one of the two. Compare that total with `fees.total`:
- **Your broker costs more:** put the difference in dollars in `slip` and run the calculator again. At $9.50 an order, a two-leg round trip costs $19.00 instead of $5.65, so `slip` is 13.35.
- **Your broker costs less:** the calculator overstates your cost, so the real result should be slightly better.

To change the estimate for good, edit `scripts/optcalc/src/fees.rs`. Some tests, examples and dollar figures in the guides use the current fees, so they will need updating too.

## Try it
Ask your agent something like:
- "I think QQQ will drop in the next two weeks. What's the safest way to trade that?"
- "SPY 675/673 put spread for 0.55 credit. Should I take it?"
- "I own 100 shares and I'm worried about a crash. What would protection cost?"

Or run the calculator yourself, from the `options-trading` folder:
```sh
sh scripts/optcalc.sh trade - <<'JSON'
{"underlying":"XSP","spot":682,"expiry":"2027-02-19","settle":"cash","account":5000,"openRisk":0,"legs":[
  {"side":"sell","type":"put","strike":675,"price":10.58},
  {"side":"buy","type":"put","strike":673,"price":10.00}]}
JSON
```
`sh scripts/optcalc.sh --help` explains the fields.

## What it can't do
- **It isn't proven to make money.** It hasn't been tested against real historical option prices or real fills.
- It has no live prices. Your agent needs a source of quotes, or you paste them in.
- The calculator refuses covered calls, cash-secured puts and collars, because it can't see your shares or cash. The skill has separate steps for those.
- A stated maximum loss is an estimate. Fees, early assignment or an exit that won't fill can add to it. `references/risk.md` explains how.
- Broker rules and fees change. Most were checked on 30 December 2026.

The price history, quotes and trades in `evals/files` are simulated for testing. They are not market data.

## Not financial advice
This is for education. Options can lose all the money you put in, and some positions can lose more. You are responsible for your own trades. Check every figure with your broker first.

## Licence
[MIT](LICENSE) © 2026 Season Saw
