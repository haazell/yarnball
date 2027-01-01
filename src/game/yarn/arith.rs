use super::Yarn;
use crate::decimal::Decimal;
use std::ops::{Add, AddAssign, Sub, SubAssign, Mul, MulAssign, Div, DivAssign};

impl Add for Yarn {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self { amount: self.amount + rhs.amount }
    }
}

impl AddAssign for Yarn {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Yarn {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self { amount: self.amount - rhs.amount }
    }
}

impl SubAssign for Yarn {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Yarn {
    /// Computes `self - rhs`, returning [`None`] if `self < rhs`.
    #[must_use]
    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        (self >= rhs).then(|| self - rhs)
    }
}

impl Mul<Decimal> for Yarn {
    type Output = Self;

    fn mul(self, rhs: Decimal) -> Self::Output {
        Self { amount: self.amount * rhs }
    }
}

impl MulAssign<Decimal> for Yarn {
    fn mul_assign(&mut self, rhs: Decimal) {
        *self = *self * rhs;
    }
}

impl Div<Decimal> for Yarn {
    type Output = Self;

    #[track_caller]
    fn div(self, rhs: Decimal) -> Self::Output {
        Self { amount: self.amount / rhs }
    }
}

impl DivAssign<Decimal> for Yarn {
    #[track_caller]
    fn div_assign(&mut self, rhs: Decimal) {
        *self = *self / rhs;
    }
}

#[cfg(test)]
mod tests {
    use super::Yarn;

    #[test]
    fn checked_sub_returns_none_out_of_range() {
        let three = Yarn::from_f64(3.0);
        let five = Yarn::from_f64(5.0);
        assert_eq!(three.checked_sub(five), None);
    }
}
