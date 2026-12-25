use super::Decimal;
use std::cmp::Ordering;

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.significand == 0.0, other.significand == 0.0) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self
                .exponent
                .cmp(&other.exponent)
                .then_with(|| self.significand.total_cmp(&other.significand))
        }
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for Decimal {}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;

    fn assert_ordered(smaller: Decimal, bigger: Decimal) {
        assert!(smaller < bigger);
        assert!(bigger > smaller);
        assert!(smaller != bigger);
    }

    #[test]
    fn zero_is_below_every_positive_value() {
        assert_ordered(Decimal::ZERO, Decimal::MIN_POSITIVE);
    }

    #[test]
    fn exponent_decides_first() {
        assert_ordered(Decimal::new(9.0, 1), Decimal::new(1.0, 9));
    }

    #[test]
    fn significand_decides_second() {
        assert_ordered(Decimal::new(1.0, 1), Decimal::new(9.0, 1));
    }
}
