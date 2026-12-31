use super::{Decimal, saturating_normalize_with_wide_exponent};
use std::ops::{Div, DivAssign};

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
        saturating_normalize_with_wide_exponent(significand, exponent)
    }
}

impl DivAssign for Decimal {
    #[track_caller]
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;

    #[test]
    fn subtracts_exponents() {
        assert_eq!(Decimal::new(6.0, 7) / Decimal::new(3.0, 4), Decimal::new(2.0, 3));
    }

    #[test]
    #[should_panic = "divide by zero"]
    fn by_zero_panics() {
        let _ = Decimal::new(1.0, 0) / Decimal::ZERO;
    }

    #[test]
    fn zero_dividend_is_zero() {
        assert_eq!(Decimal::ZERO / Decimal::pow10(0), Decimal::ZERO);
    }

    #[test]
    fn saturates_out_of_range() {
        assert_eq!(Decimal::MAX / Decimal::MIN_POSITIVE, Decimal::MAX);
        assert_eq!(Decimal::MIN_POSITIVE / Decimal::MAX, Decimal::ZERO);
    }

    #[test]
    fn does_not_overflow_when_borrow_fits() {
        assert_eq!(
            Decimal::new(1.0, i64::MAX) / Decimal::new(5.0, -1),
            Decimal::new(2.0, i64::MAX),
        );
    }
}
