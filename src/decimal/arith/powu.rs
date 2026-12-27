use super::{Decimal, pow};

impl Decimal {
    /// Computes `self^exponent`, saturating if the result is out of range.
    #[must_use]
    pub fn powu(self, exponent: u64) -> Self {
        pow(self, exponent, Self::pow10(0))
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;

    #[test]
    fn multiplies_exponents() {
        assert_eq!(Decimal::new(2.0, 3).powu(3), Decimal::new(8.0, 9));
    }

    #[test]
    fn zero_exponent_is_one() {
        let one = Decimal::pow10(0);
        assert_eq!(Decimal::ZERO.powu(0), one);
        assert_eq!(Decimal::MAX.powu(0), one);
    }

    #[test]
    fn one_exponent_is_identity() {
        assert_eq!(Decimal::MAX.powu(1), Decimal::MAX);
        assert_eq!(Decimal::ZERO.powu(1), Decimal::ZERO);
    }

    #[test]
    fn saturates_out_of_range() {
        assert_eq!(Decimal::MAX.powu(2), Decimal::MAX);
    }
}
