mod arith;

use crate::decimal::Decimal;

/// An amount of yarn, the game's currency.
/// 
/// Arithmetic operators saturate to [`MAX`](Self::MAX) and [`ZERO`](Self::ZERO)
/// when too large and too small respectively.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Yarn {
    amount: Decimal,
}

impl Yarn {
    /// The value zero, the smallest amount of yarn that can be represented.
    pub const ZERO: Self = Self { amount: Decimal::ZERO };

    /// The largest amount of yarn that can be represented.
    #[expect(dead_code, reason = "completes the limits API; not used yet")]
    pub const MAX: Self = Self { amount: Decimal::MAX };

    /// Creates a value equal to `significand × exponent^10`.
    /// 
    /// The result is saturated to [`MAX`](Self::MAX) and [`ZERO`](Self::ZERO)
    /// when too large and too small respectively.
    /// 
    /// # Panics
    /// 
    /// Panics if `significand` is non-finite or negative.
    #[expect(dead_code, reason = "completes the constructor API; not used yet")]
    #[must_use]
    #[track_caller]
    pub fn new(significand: f64, exponent: i64) -> Self {
        Self { amount: Decimal::saturating_normalize(significand, exponent) }
    }

    /// Converts an [`f64`] into a [`Yarn`].
    /// 
    /// # Panics
    /// 
    /// Panics if `value` is non-finite.
    #[must_use]
    #[track_caller]
    pub fn from_f64(value: f64) -> Self {
        Self { amount: Decimal::from_f64(value) }
    }
}
