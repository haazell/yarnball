use thiserror::Error;

/// An unsigned floating-point number stored as `significand × 10^exponent`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Decimal {
    significand: f64,
    exponent: i64,
}

impl Decimal {
    /// The value zero, the smallest value that can be represented.
    /// 
    /// Zero is canonically represented as `0.0 × 10^0`.
    pub const ZERO: Self = Self {
        significand: 0.0,
        exponent: 0,
    };

    /// The smallest positive value that can be represented.
    pub const MIN_POSITIVE: Self = Self {
        significand: 1.0,
        exponent: i64::MIN,
    };

    /// The largest value that can be represented.
    pub const MAX: Self = Self {
        significand: 10_f64.next_down(),
        exponent: i64::MAX,
    };

    /// Returns the significand, which is either zero or in `1.0..10.0`.
    #[expect(dead_code, reason = "completes the accessor API; not used yet")]
    #[must_use]
    pub fn significand(&self) -> f64 {
        self.significand
    }

    #[must_use]
    pub fn exponent(&self) -> i64 {
        self.exponent
    }
}
