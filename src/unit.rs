use std::{
    fmt::Display,
    ops::{Add, Div},
};

use fraction::{Fraction, ToPrimitive};

pub type Matrai = u64;
type Edam = fraction::Fraction;

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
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
    pub fn from_matrai(m: Matrai, n: Matrai) -> Self {
        return Self::new(m / n, m % n, n);
    }
    pub fn whole(&self) -> &u64 {
        return &self.whole;
    }
    pub fn position(&self) -> &Edam {
        return &self.position;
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

impl Div<Talam> for Aksara {
    type Output = Avartana;
    fn div(self, rhs: Talam) -> Self::Output {
        let whole = self.whole / rhs.count;
        let carry_a = self.whole % rhs.count;
        let carry_b = self.position;
        // TODO: unwraps?
        let aks = Aksara::new(
            carry_a,
            *carry_b.numer().unwrap(),
            *carry_b.denom().unwrap(),
        );
        return Avartana::new(whole, aks, rhs);
    }
}

impl Display for Aksara {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}a{}e", self.whole, self.position)
    }
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub struct Talam {
    count: u64,
}

impl Talam {
    pub fn new(count: u64) -> Self {
        Self { count }
    }
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub struct Avartana {
    whole: u64,
    position: Aksara,
    talam: Talam,
}

impl Avartana {
    pub fn new(w: u64, p: Aksara, t: Talam) -> Self {
        Self {
            whole: w,
            position: p,
            talam: t,
        }
    }
    pub fn whole(&self) -> &u64 {
        return &self.whole;
    }
    pub fn position(&self) -> &Aksara {
        return &self.position;
    }
    pub fn talam(&self) -> &Talam {
        return &self.talam;
    }
}

impl Display for Avartana {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}av{}", self.whole, self.position)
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

    #[test]
    fn test_avartana_simple() {
        let a = Aksara::new(2, 3, 5) + Aksara::new(1, 3, 6);
        let t = Talam::new(8);
        let c = a / t;
        assert_eq!(c, Avartana::new(0, Aksara::new(4, 1, 10), Talam::new(8)));
    }

    #[test]
    fn test_avartana_overflow() {
        let a = Aksara::new(2, 3, 5) + Aksara::new(7, 3, 6);
        let t = Talam::new(8);
        let c = a / t;
        assert_eq!(c, Avartana::new(1, Aksara::new(2, 1, 10), Talam::new(8)));
    }
}
