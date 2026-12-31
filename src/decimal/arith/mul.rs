use super::{Decimal, saturating_normalize_with_wide_exponent};
use std::ops::{Mul, MulAssign};

impl Mul for Decimal {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        if self == Self::ZERO || rhs == Self::ZERO {
            return Self::ZERO;
        }
        
        let significand = self.significand * rhs.significand;
        let exponent = i128::from(self.exponent) + i128::from(rhs.exponent);
        saturating_normalize_with_wide_exponent(significand, exponent)
    }
}

impl MulAssign for Decimal {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;

    #[test]
    fn adds_exponents() {
        assert_eq!(Decimal::new(2.0, 3) * Decimal::new(3.0, 4), Decimal::new(6.0, 7));
    }

    #[test]
    fn by_zero_is_zero() {
        assert_eq!(Decimal::ZERO * Decimal::ZERO, Decimal::ZERO);
        assert_eq!(Decimal::ZERO * Decimal::MAX, Decimal::ZERO);
        assert_eq!(Decimal::MAX * Decimal::ZERO, Decimal::ZERO);
    }

    #[test]
    fn saturates_out_of_range() {
        assert_eq!(Decimal::MAX * Decimal::MAX, Decimal::MAX);
        assert_eq!(Decimal::MIN_POSITIVE * Decimal::MIN_POSITIVE, Decimal::ZERO);
    }

    #[test]
    fn does_not_underflow_when_carry_fits() {
        assert_eq!(
            Decimal::new(5.0, i64::MIN) * Decimal::new(5.0, -1),
            Decimal::new(2.5, i64::MIN),
        );
    }
}
