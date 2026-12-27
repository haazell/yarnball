use super::{Decimal, pow10, saturate};
use std::ops::{Add, AddAssign};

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

#[cfg(test)]
mod tests {
    use super::Decimal;

    #[test]
    fn aligns_exponents() {
        assert_eq!(Decimal::new(5.0, 1) + Decimal::new(1.0, 2), Decimal::new(1.5, 2));
        assert_eq!(Decimal::new(1.0, 2) + Decimal::new(5.0, 1), Decimal::new(1.5, 2));
    }

    #[test]
    fn zero_is_identity() {
        assert_eq!(Decimal::ZERO + Decimal::ZERO, Decimal::ZERO);
        assert_eq!(Decimal::ZERO + Decimal::MAX, Decimal::MAX);
        assert_eq!(Decimal::MAX + Decimal::ZERO, Decimal::MAX);
    }

    #[test]
    fn saturates_out_of_range() {
        assert_eq!(Decimal::MAX + Decimal::MAX, Decimal::MAX);
    }
}
