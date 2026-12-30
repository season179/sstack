//! moomoo MY fixed plan, checked 30 Dec 2026: https://www.moomoo.com/my/support/topic9_271
//! An estimate for other brokers. IBKR charges by contract and exchange, so compare its order preview.
use crate::input::Side;

const PLATFORM: f64 = 0.45;
const PLATFORM_MIN: f64 = 0.99;
const COMMISSION: f64 = 0.20;
/// Options at or below this price per share pay no commission.
pub const COMMISSION_FREE_UP_TO: f64 = 0.10;
const PER_CONTRACT: f64 = 0.0122 + 0.025 + 0.18 + 0.0003;
const SALE_RATE: f64 = 0.000_020_6;
const SALE_MIN: f64 = 0.01;

/// Fee for one leg of one order. Every leg pays its own platform minimum.
pub fn leg_fee(side: Side, price: f64, qty: u32) -> f64 {
    let qty = f64::from(qty);
    let commission = if price > COMMISSION_FREE_UP_TO { COMMISSION * qty } else { 0.0 };
    let sale = match side {
        Side::Sell => (SALE_RATE * price * 100.0 * qty).max(SALE_MIN),
        Side::Buy => 0.0,
    };
    (PLATFORM * qty).max(PLATFORM_MIN) + commission + PER_CONTRACT * qty + sale
}
