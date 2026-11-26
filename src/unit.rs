use std::{fmt::Display, ops::Add};

use fraction::{Fraction, ToPrimitive};

pub type Matrai = u64;
type Edam = fraction::Fraction;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aksara {
    whole: u64,
    position: Edam,
}
// "metric"
impl Aksara {
    pub fn new(whole: u64, m: u64, n: u64) -> Self {
        return Self {
            whole,
            position: Fraction::new(m, n),
        };
    }
    pub fn zero() -> Self {
        return Self {
            whole: 0u64,
            position: Fraction::new(0u64, 1u64),
        };
    }
    pub fn from_matrai(m: Matrai, n: u64) -> Self {
        return Self::new(m / n, m % n, n);
    }
}
impl Add for Aksara {
    type Output = Aksara;
    fn add(self, rhs: Self) -> Self::Output {
        let mut position = self.position + rhs.position;
        let carry = position.floor().to_u64().unwrap();
        position -= carry;
        let whole = self.whole + rhs.whole + carry;
        Aksara { whole, position }
    }
}
impl Display for Aksara {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}a{}e", self.whole, self.position)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_matrai_add() {
        let a: Matrai = 4;
        let b: Matrai = 8;
        assert_eq!(a + b, 12);
    }

    #[test]
    fn test_aksara_add_zero() {
        let a = Aksara::zero();
        let b = Aksara::new(0, 0, 3);
        let c = Aksara::new(0, 0, 4);
        assert_eq!(a + b, c);
    }

    #[test]
    fn test_aksara_add_simple() {
        let a = Aksara::new(1, 2, 4);
        let b = Aksara::new(1, 3, 6);
        let c = Aksara::new(3, 0, 4);
        assert_eq!(a + b, c);
    }

    #[test]
    fn test_aksara_add_overflow() {
        let a = Aksara::new(2, 3, 5);
        let b = Aksara::new(1, 3, 6);
        let c = Aksara::new(4, 1, 10);
        assert_eq!(a + b, c);
    }
}
