use super::{Decimal, NormalizeError};
use std::ops::{Add, AddAssign, Sub, SubAssign, Mul, MulAssign, Div, DivAssign};

impl Decimal {
    /// Computes `self^exponent`, saturating if the result is out of range.
    #[must_use]
    pub fn powu(self, exponent: u64) -> Self {
        pow(self, exponent, Self::pow10(0))
    }
}

impl Add for Decimal {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        if self == Self::ZERO {
            return rhs;
        }
        
        if rhs == Self::ZERO {
            return self;
        }

        let (bigger, smaller) = if self.exponent >= rhs.exponent {
            (self, rhs)
        } else {
            (rhs, self)
        };

        let gap = bigger.exponent.abs_diff(smaller.exponent);
        let significand = bigger.significand + smaller.significand / pow10(gap);
        saturate(Self::normalize(significand, bigger.exponent))
    }
}

impl AddAssign for Decimal {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Decimal {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        if self <= rhs {
            return Self::ZERO;
        }

        if rhs == Self::ZERO {
            return self;
        }

        let gap = self.exponent.abs_diff(rhs.exponent);
        let significand = self.significand - rhs.significand / pow10(gap);
        saturate(Self::normalize(significand, self.exponent))
    }
}

impl SubAssign for Decimal {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for Decimal {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        if self == Self::ZERO || rhs == Self::ZERO {
            return Self::ZERO;
        }
        
        let significand = self.significand * rhs.significand;
        let exponent = i128::from(self.exponent) + i128::from(rhs.exponent);
        saturate(normalize_with_wide_exponent(significand, exponent))
    }
}

impl MulAssign for Decimal {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Div for Decimal {
    type Output = Self;

    #[track_caller]
    fn div(self, rhs: Self) -> Self::Output {
        assert!(rhs != Self::ZERO, "attempt to divide by zero");

        if self == Self::ZERO {
            return Self::ZERO;
        }
        
        let significand = self.significand / rhs.significand;
        let exponent = i128::from(self.exponent) - i128::from(rhs.exponent);
        saturate(normalize_with_wide_exponent(significand, exponent))
    }
}

impl DivAssign for Decimal {
    #[track_caller]
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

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

/// Like [`Decimal::normalize`], but takes an [`i128`] exponent.
#[track_caller]
fn normalize_with_wide_exponent(
    mut significand: f64,
    mut exponent: i128,
) -> Result<Decimal, NormalizeError> {
    // This looks a lot like `Decimal::normalize`, but de-duplicating it would
    // mean making `normalize` call this function. Only arithmetic needs the
    // wide exponent, so I'd rather accept the duplication.

    assert!(significand.is_finite(), "expected finite significand, found {significand}");
    assert!(significand >= 0.0, "expected nonnegative significand, found {significand}");

    if significand == 0.0 {
        return Ok(Decimal::ZERO);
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
        Ok(exponent) => Ok(Decimal::new(significand, exponent)),
        Err(_) if exponent < 0 => Err(NormalizeError::Underflow),
        Err(_) => Err(NormalizeError::Overflow),
    }
}

fn saturate(result: Result<Decimal, NormalizeError>) -> Decimal {
    match result {
        Ok(value) => value,
        Err(NormalizeError::Overflow) => Decimal::MAX,
        Err(NormalizeError::Underflow) => Decimal::ZERO,
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;

    #[test]
    fn powu_multiplies_exponents() {
        assert_eq!(Decimal::new(2.0, 3).powu(3), Decimal::new(8.0, 9));
    }

    #[test]
    fn powu_zero_exponent_is_one() {
        let one = Decimal::pow10(0);
        assert_eq!(Decimal::ZERO.powu(0), one);
        assert_eq!(Decimal::MAX.powu(0), one);
    }

    #[test]
    fn powu_one_exponent_is_identity() {
        assert_eq!(Decimal::MAX.powu(1), Decimal::MAX);
        assert_eq!(Decimal::ZERO.powu(1), Decimal::ZERO);
    }

    #[test]
    fn powu_saturates_out_of_range() {
        assert_eq!(Decimal::MAX.powu(2), Decimal::MAX);
    }

    #[test]
    fn add_aligns_exponents() {
        assert_eq!(Decimal::new(5.0, 1) + Decimal::new(1.0, 2), Decimal::new(1.5, 2));
        assert_eq!(Decimal::new(1.0, 2) + Decimal::new(5.0, 1), Decimal::new(1.5, 2));
    }

    #[test]
    fn add_zero_is_identity() {
        assert_eq!(Decimal::ZERO + Decimal::ZERO, Decimal::ZERO);
        assert_eq!(Decimal::ZERO + Decimal::MAX, Decimal::MAX);
        assert_eq!(Decimal::MAX + Decimal::ZERO, Decimal::MAX);
    }

    #[test]
    fn add_saturates_out_of_range() {
        assert_eq!(Decimal::MAX + Decimal::MAX, Decimal::MAX);
    }

    #[test]
    fn sub_aligns_exponents() {
        assert_eq!(Decimal::new(1.0, 2) - Decimal::new(5.0, 1), Decimal::new(5.0, 1));
    }

    #[test]
    fn sub_zero_is_identity() {
        let value = Decimal::new(2.0, -500);
        assert_eq!(value - Decimal::ZERO, value);
    }

    #[test]
    fn sub_saturates_out_of_range() {
        assert_eq!(Decimal::ZERO - Decimal::MAX, Decimal::ZERO);
    }

    #[test]
    fn mul_adds_exponents() {
        assert_eq!(Decimal::new(2.0, 3) * Decimal::new(3.0, 4), Decimal::new(6.0, 7));
    }

    #[test]
    fn mul_by_zero_is_zero() {
        assert_eq!(Decimal::ZERO * Decimal::ZERO, Decimal::ZERO);
        assert_eq!(Decimal::ZERO * Decimal::MAX, Decimal::ZERO);
        assert_eq!(Decimal::MAX * Decimal::ZERO, Decimal::ZERO);
    }

    #[test]
    fn mul_saturates_out_of_range() {
        assert_eq!(Decimal::MAX * Decimal::MAX, Decimal::MAX);
        assert_eq!(Decimal::MIN_POSITIVE * Decimal::MIN_POSITIVE, Decimal::ZERO);
    }

    #[test]
    fn mul_does_not_underflow_when_carry_fits() {
        assert_eq!(
            Decimal::new(5.0, i64::MIN) * Decimal::new(5.0, -1),
            Decimal::new(2.5, i64::MIN),
        );
    }

    #[test]
    fn div_subtracts_exponents() {
        assert_eq!(Decimal::new(6.0, 7) / Decimal::new(3.0, 4), Decimal::new(2.0, 3));
    }

    #[test]
    #[should_panic = "divide by zero"]
    fn div_by_zero_panics() {
        let _ = Decimal::new(1.0, 0) / Decimal::ZERO;
    }

    #[test]
    fn div_zero_dividend_is_zero() {
        assert_eq!(Decimal::ZERO / Decimal::pow10(0), Decimal::ZERO);
    }

    #[test]
    fn div_saturates_out_of_range() {
        assert_eq!(Decimal::MAX / Decimal::MIN_POSITIVE, Decimal::MAX);
        assert_eq!(Decimal::MIN_POSITIVE / Decimal::MAX, Decimal::ZERO);
    }

    #[test]
    fn div_does_not_overflow_when_borrow_fits() {
        assert_eq!(
            Decimal::new(1.0, i64::MAX) / Decimal::new(5.0, -1),
            Decimal::new(2.0, i64::MAX),
        );
    }
}
