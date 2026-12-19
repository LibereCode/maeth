//! Number-LARPing struct, used to represent precision for large floating numbers.

use std::{
    fmt::{self, Display},
    ops::{Add, Div, Mul, Sub},
};

/// Uses 2 `f64` to essentially act as a `f128`.
///
/// Implementations: `+`, `-`, `*`, `/`, `Display`
#[derive(Clone, Copy, Debug)]
pub struct DoubleFloat {
    pub hi: f64,
    pub lo: f64,
}
/// The resulting sum can truncate the real sum. Here we return the resulting sum
/// and the amount of that error.
/// ```rust
/// use maeth::big_num::two_sum;
/// let (a, b) = (f64::MAX, 5_f64);
/// let (sum,err) = two_sum(f64::MAX, b);
/// assert_eq!(sum, a);
/// assert_eq!(err, b);
/// ```
#[must_use]
pub fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let sum = a + b;
    let b_virt = sum - a; // ->b
    let err = (a - (sum - b_virt)) // ->0
    + (b - b_virt); // ->0
    (sum, err)
}

impl DoubleFloat {
    #[must_use]
    /// Create a `DoubleFloat` from a `f64`.
    ///
    /// # Example
    /// ```rust
    /// use maeth::big_num::DoubleFloat;
    /// let df = DoubleFloat::from(23_f64);
    /// assert_eq!((df.hi, df.lo), (23_f64, 0_f64));
    /// ```
    pub fn from_parts(a: f64, b: f64) -> Self {
        let (hi, lo) = two_sum(a, b);
        Self { hi, lo }
    }
}
// WARN Do **NOT** impl `Into<f64>` for `DoubleFloat`
impl<T: Into<f64>> From<T> for DoubleFloat {
    /// Create a `DoubleFloat` from a `T`,
    /// where `T` can `Into<f64>`.
    ///
    /// # Example
    /// ```rust
    /// use maeth::big_num::DoubleFloat;
    /// let df = DoubleFloat::from(23_f64);
    /// assert_eq!((df.hi, df.lo), (23_f64, 0_f64));
    /// ```
    fn from(value: T) -> Self {
        Self {
            hi: value.into(),
            lo: 0f64,
        }
    }
}
/// Addition (`+`)
///
/// # Example
/// ```rust
/// use maeth::big_num::{DoubleFloat, plus};
/// let sum = plus(&DoubleFloat::from(6), &DoubleFloat::from(7));
/// assert_eq!(sum.hi, 13_f64);
/// assert_eq!(sum.lo, 0_f64);
/// ```
#[must_use]
pub fn plus(lhs: &DoubleFloat, rhs: &DoubleFloat) -> DoubleFloat {
    let (sum, err) = two_sum(lhs.hi, rhs.hi);
    DoubleFloat::from_parts(sum, err + lhs.lo + rhs.lo)
}
impl Add for DoubleFloat {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        plus(&self, &rhs)
    }
}
/// Subtraction (`-`)
///
/// # Example
/// ```rust
/// use maeth::big_num::{DoubleFloat, minus};
/// let sum = minus(&DoubleFloat::from(6), &DoubleFloat::from(7));
/// assert_eq!(sum.hi, -1_f64);
/// assert_eq!(sum.lo, 0_f64);
/// ```
#[must_use]
pub fn minus(lhs: &DoubleFloat, rhs: &DoubleFloat) -> DoubleFloat {
    lhs.add(DoubleFloat {
        hi: -rhs.hi,
        lo: -rhs.lo,
    })
}
impl Sub for DoubleFloat {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        minus(&self, &rhs)
    }
}
/// Multiplication (`*`)
///
/// # Example
/// ```rust
/// use maeth::big_num::{DoubleFloat, multiply};
/// let lhs = DoubleFloat::from(2e3_f64);
/// let rhs = DoubleFloat::from(3e20_f64);
/// let prod = multiply(&lhs, &rhs);
/// assert_eq!(prod.hi, 6e23_f64);
/// assert_eq!(prod.lo, -16777216.0);
/// ```
///
/// # Proof
/// $$
/// `(a_hi+a_lo)(b_hi+b_lo)`
///  = `a_hi*b_hi` + `a_hi*b_lo` + `a_lo*b_hi` + `a_lo*b_lo`
/// $$
///
/// # TODO:
/// - [ ] Handle `f64::NaN` and `0_f64`
#[must_use]
pub fn multiply(lhs: &DoubleFloat, rhs: &DoubleFloat) -> DoubleFloat {
    let prod = lhs.hi * rhs.hi;
    let err = lhs.hi.mul_add(rhs.hi, -prod) // $ (a_hi*b_hi - a_hi*b_hi) -> 0 $
            + lhs.hi * rhs.lo  // -> 0
            + lhs.lo * rhs.hi  // -> 0
            + lhs.lo * rhs.lo; // -> 0
    DoubleFloat::from_parts(prod, err)
}
impl Mul for DoubleFloat {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        multiply(&self, &rhs)
    }
}
#[must_use]
/// Division (`/`)
///
/// # Example
/// ```rust
/// use maeth::big_num::{DoubleFloat, division};
/// let lhs = DoubleFloat::from(6e23_f64);
/// let rhs = DoubleFloat::from(3e3_f64);
/// let quotient = division(&lhs, &rhs);
/// assert_eq!(quotient.hi, 2e20_f64);
/// assert_eq!(quotient.lo, 5592.405333333333);
/// ```
///
/// # Proof
/// where $ lo ≐ 0 $ ; $ lo != 0 $ ; x = $ hi + lo $
/// when $ lo/hi ≐ 0 $: $ 1/(1+x) ≅ 1-x $
/// $$
/// 1/(hi+lo) = 1/hi * 1/(1+lo/hi)
///     ≅ (1/h)(1-(l/h)) = 1/h - l/h²
/// $$
///
/// # TODO:
/// - [ ] Handle `f64::NaN` and `0_f64`
pub fn division(lhs: &DoubleFloat, rhs: &DoubleFloat) -> DoubleFloat {
    let q1 = DoubleFloat::from(lhs.hi / rhs.hi);
    let r1 = minus(lhs, &multiply(rhs, &q1)); // remainder 1 -> 0; `rhs.lo` used indirectly
    let q2 = DoubleFloat::from(r1.hi / rhs.hi); // -> 0
    let r2 = minus(&r1, &multiply(rhs, &q2)); // remainder 2 -> 0; `rhs.lo` used indirectly
    let q3 = DoubleFloat::from(r2.hi / rhs.hi); // -> 0
    q1 + q2 + q3
}
impl Div for DoubleFloat {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        let q1 = Self::from(self.hi / rhs.hi);
        let r1 = self - rhs * q1; // remainder 1 -> 0; `rhs.lo` used indirectly
        let q2 = Self::from(r1.hi / rhs.hi); // -> 0
        let r2 = r1 - rhs * q2; //   remainder 2 -> 0; `rhs.lo` used indirectly
        let q3 = Self::from(r2.hi / rhs.hi); // -> 0
        q1 + q2 + q3
    }
}
impl Display for DoubleFloat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        let sum = self.hi + self.lo;
        if sum.abs() >= 1e-6 && sum.abs() < 1e9 {
            write!(f, "{sum}")
        } else {
            write!(f, "{sum:.6e}")
        }
    }
}

pub fn run() {
    println!("--- DoubleFloat ---"); // ---

    let lhs = DoubleFloat::from(2e3_f64);
    let rhs = DoubleFloat::from(3e20_f64);
    let prod = lhs * rhs;
    println!("2e3_f64 * 3e20_f64 == {prod}");

    let lhs = DoubleFloat::from(6e23_f64);
    let rhs = DoubleFloat::from(3e3_f64);
    let quotient = lhs / rhs;
    println!("6e23_f64 / 3e3_f64 == {quotient}");

    println!(); // ---
}

// #TODO:
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plus() {}
}
