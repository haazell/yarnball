mod add;
mod sub;
mod mul;
mod div;
mod powu;

use super::Decimal;
use std::ops::Mul;

/// Computes `10^n` as an [`f64`], returning [`f64::INFINITY`] once the result
/// exceeds [`f64::MAX`].
fn pow10(exponent: u64) -> f64 {
    pow(10.0, exponent, 1.0)
}

/// Computes `base^exponent` using repeated squaring.
fn pow<T>(mut base: T, mut exponent: u64, one: T) -> T
where
    T: Copy + Mul<Output = T>,
{
    let mut result = one;

    while exponent > 0 {
        if exponent & 1 == 1 {
            result = result * base;
        }

        base = base * base;
        exponent >>= 1;
    }

    result
}

/// Like [`Decimal::saturating_normalize`], but takes an [`i128`] exponent.
#[track_caller]
fn saturating_normalize_with_wide_exponent(
    mut significand: f64,
    mut exponent: i128,
) -> Decimal {
    // This looks a lot like `Decimal::normalize`, but de-duplicating it would 
    // mean making `normalize` call this function. Only arithmetic needs the
    // wide exponent, so I'd rather accept the duplication.

    assert!(significand.is_finite(), "expected finite significand, found {significand}");
    assert!(significand >= 0.0, "expected nonnegative significand, found {significand}");

    if significand == 0.0 {
        return Decimal::ZERO;
    }

    while significand >= 10.0 {
        significand /= 10.0;
        exponent += 1;
    }

    while significand < 1.0 {
        significand *= 10.0;
        exponent -= 1;
    }

    match i64::try_from(exponent) {
        Ok(exponent) => Decimal::new(significand, exponent),
        Err(_) if exponent < 0 => Decimal::ZERO,
        Err(_) => Decimal::MAX,
    }
}
