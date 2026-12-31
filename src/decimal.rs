mod cmp;
mod arith;

use thiserror::Error;

/// An unsigned floating-point number stored as `significand × 10^exponent`.
/// 
/// Arithmetic operators saturate to [`MAX`](Self::MAX) and [`ZERO`](Self::ZERO)
/// when too large and too small respectively.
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

impl Decimal {
    /// Creates a value equal to `significand × 10^exponent`.
    /// 
    /// # Panics
    /// 
    /// Panics if:
    /// - `significand` is non-finite or negative
    /// - `significand` is zero and `exponent` is nonzero
    /// - `significand` is nonzero and not in `1.0..10.0`
    #[must_use]
    #[track_caller]
    pub const fn new(significand: f64, exponent: i64) -> Self {
        assert!(significand.is_finite(), "expected finite significand");
        assert!(significand >= 0.0, "expected nonnegative significand");
        
        if significand == 0.0 {
            assert!(exponent == 0, "expected zero exponent with zero significand");
            return Self::ZERO;
        }

        assert!(
            significand.abs() >= 1.0 && significand.abs() < 10.0,
            "expected significand in `1.0..10.0` for nonzero values",
        );

        Self { significand, exponent }
    }

    /// Creates a value equal to `significand × 10^exponent`, normalizing it
    /// so that `1.0 <= significand < 10.0`.
    /// 
    /// Normalization may introduce small floating-point rounding errors.
    /// 
    /// # Errors
    /// 
    /// Returns [`Err`] if the normalized exponent does not fit in an [`i64`].
    /// 
    /// # Panics
    /// 
    /// Panics if `significand` is non-finite or negative.
    #[track_caller]
    pub fn normalize(mut significand: f64, mut exponent: i64) -> Result<Self, NormalizeError> {
        assert!(significand.is_finite(), "expected finite significand, found {significand}");
        assert!(significand >= 0.0, "expected nonnegative significand, found {significand}");

        if significand == 0.0 {
            return Ok(Self::ZERO);
        }

        while significand >= 10.0 {
            significand /= 10.0;
            exponent = exponent
                .checked_add(1)
                .ok_or(NormalizeError::Overflow)?;
        }

        while significand < 1.0 {
            significand *= 10.0;
            exponent = exponent
                .checked_sub(1)
                .ok_or(NormalizeError::Underflow)?;
        }
        
        Ok(Self::new(significand, exponent))
    }

    /// Creates a value equal to `significand × 10^exponent`, normalizing it
    /// so that `1.0 <= significand < 10.0`.
    /// 
    /// The result is saturated to [`MAX`](Self::MAX) and [`ZERO`](Self::ZERO)
    /// when too large and too small respectively.
    /// 
    /// Normalization may introduce small floating-point rounding errors.
    /// 
    /// # Panics
    /// 
    /// Panics if `significand` is non-finite or negative.
    #[track_caller]
    pub fn saturating_normalize(significand: f64, exponent: i64) -> Self {
        match Self::normalize(significand, exponent) {
            Ok(value) => value,
            Err(NormalizeError::Overflow) => Decimal::MAX,
            Err(NormalizeError::Underflow) => Decimal::ZERO,
        }
    }

    /// Converts an [`f64`] into a [`Decimal`].
    /// 
    /// Like [`Decimal::normalize`], this may introduce small floating-point
    /// rounding errors.
    /// 
    /// # Panics
    /// 
    /// Panics if `value` is non-finite.
    #[must_use]
    #[track_caller]
    pub fn from_f64(value: f64) -> Self {
        Self::normalize(value, 0)
            .expect("`f64` base 10 exponent always fits in an `i64`")
    }

    /// Creates a value equal to `10^exponent`.
    #[must_use]
    pub fn pow10(exponent: i64) -> Self {
        Self::new(1.0, exponent)
    }
}

/// The error returned by [`Decimal::normalize`] when the normalized exponent
/// does not fit in an [`i64`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum NormalizeError {
    #[error("value is too large")]
    Overflow,

    #[error("value is too small")]
    Underflow,
}

#[cfg(test)]
mod tests {
    use super::{Decimal, NormalizeError};
    use std::panic::catch_unwind;

    #[test]
    fn zero_is_canonical() {
        for zero in [
            Decimal::new(0.0, 0),
            Decimal::normalize(0.0, 100).unwrap(),
        ] {
            assert_eq!(zero.significand, Decimal::ZERO.significand);
            assert_eq!(zero.exponent, Decimal::ZERO.exponent);
        }
    }

    #[test]
    fn new_rejects_non_finite_significand() {
        for non_finite in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(catch_unwind(|| Decimal::new(non_finite, 0)).is_err());
        }
    }

    #[test]
    #[should_panic = "expected nonnegative significand"]
    fn new_rejects_negative_significand() {
        let _ = Decimal::new(-1.0, 0);
    }

    #[test]
    #[should_panic = "expected zero exponent"]
    fn new_rejects_zero_significand_and_nonzero_exponent() {
        let _ = Decimal::new(0.0, 1);
    }

    #[test]
    #[should_panic = "expected significand in `1.0..10.0`"]
    fn new_rejects_significand_between_zero_and_one() {
        let _ = Decimal::new(0.5, 0);
    }

    #[test]
    #[should_panic = "expected significand in `1.0..10.0`"]
    fn new_rejects_significand_of_ten() {
        let _ = Decimal::new(10.0, 0);
    }

    #[test]
    fn normalize_moves_significand_into_range() {
        assert_eq!(Decimal::normalize(10.0, 0), Ok(Decimal::new(1.0, 1)));
        assert_eq!(Decimal::normalize(0.1, 0), Ok(Decimal::new(1.0, -1)));
    }

    #[test]
    fn normalize_overflows_at_i64_max() {
        assert_eq!(Decimal::normalize(10.0, i64::MAX), Err(NormalizeError::Overflow));
    }

    #[test]
    fn normalize_underflows_at_i64_min() {
        assert_eq!(Decimal::normalize(0.1, i64::MIN), Err(NormalizeError::Underflow));
    }

    #[test]
    fn saturating_normalize_saturates_out_of_range() {
        assert_eq!(Decimal::saturating_normalize(10.0, i64::MAX), Decimal::MAX);
        assert_eq!(Decimal::saturating_normalize(0.1, i64::MIN), Decimal::ZERO);
    }

    #[test]
    fn from_f64_never_overflows_or_underflows() {
        let _ = Decimal::from_f64(f64::MAX);
        let _ = Decimal::from_f64(f64::MIN_POSITIVE);
    }
}
