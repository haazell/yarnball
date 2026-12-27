use super::{Decimal, pow10, saturate};
use std::ops::{Sub, SubAssign};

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

#[cfg(test)]
mod tests {
    use super::Decimal;

    #[test]
    fn aligns_exponents() {
        assert_eq!(Decimal::new(1.0, 2) - Decimal::new(5.0, 1), Decimal::new(5.0, 1));
    }

    #[test]
    fn zero_is_identity() {
        let value = Decimal::new(2.0, -500);
        assert_eq!(value - Decimal::ZERO, value);
    }

    #[test]
    fn saturates_out_of_range() {
        assert_eq!(Decimal::ZERO - Decimal::MAX, Decimal::ZERO);
    }
}
