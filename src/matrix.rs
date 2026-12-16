//! TODO: Linear-algebra.

use std::{
    array,
    fmt::Debug,
    ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign},
};

use crate::vector::VecN;

/// A Math-`Matrix`, of type `T`,
/// with `M` _rows_ (height), `N` _columns_ (width).
/// See [wikipedia's explanation](https://en.wikipedia.org/wiki/Matrix_(mathematics))
///
/// Uses `maeth::vector::VecN`, as it already impl a lot of `std::ops`.
/// Alt without: `pub struct MatrixMN<T, const M: usize, const N: usize>(pub [[T; N]; M]);`
#[derive(Debug)]
pub struct MatrixMN<T, const M: usize, const N: usize>(pub VecN<VecN<T, N>, M>);

impl<T, const M: usize, const N: usize> MatrixMN<T, M, N> {
    pub fn new(m: VecN<VecN<T, N>, M>) -> Self {
        Self(m)
    }
}

impl<T, const M: usize, const N: usize> From<[[T; N]; M]> for MatrixMN<T, M, N>
where
    T: Debug,
{
    /// Create a matrix from an _array_ of `N`-sized `T`-_arrays_.
    /// # Example
    /// ```rust
    /// use maeth::matrix::MatrixMN;
    /// let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
    /// let arr_arr: [[f32; 3]; 2] = [
    ///     [a,b,c],
    ///     [d,e,f],
    /// ];
    /// let matrix = MatrixMN::from(arr_arr);
    /// assert_eq!(&matrix.0.0[0].0, &[a,b,c]);
    /// assert_eq!(&matrix.0.0[1].0, &[d,e,f]);
    /// ```
    fn from(value: [[T; N]; M]) -> Self {
        let mut iter = value.into_iter();
        MatrixMN(VecN(array::from_fn(|_| VecN(iter.next().unwrap()))))
    }
}

impl<T, const M: usize, const N: usize> Add for MatrixMN<T, M, N>
where
    T: Add<T, Output = T> + Neg<Output = T> + Copy + Debug + Default,
{
    type Output = Self;
    /// **Matrix**-`MatrixMN` `+` operation.
    /// # Example
    /// ```rust
    /// use maeth::matrix::MatrixMN;
    /// let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
    /// let (g,h,i, j,k,l) = (7.0,8.0,9.0, 10.0,11.0,12.0);
    /// let arr_lhs: [[f32; 3]; 2] = [[a,b,c],
    ///                               [d,e,f]];
    /// let arr_rhs: [[f32; 3]; 2] = [[g,h,i],
    ///                               [j,k,l]];
    /// let mat_lhs = MatrixMN::from(arr_lhs);
    /// let mat_rhs = MatrixMN::from(arr_rhs);
    /// let matrix_sum = mat_lhs + mat_rhs;
    /// assert_eq!(&matrix_sum.0.0[0].0, &[a+g, b+h, c+i]);
    /// assert_eq!(&matrix_sum.0.0[1].0, &[d+j, e+k, f+l]);
    /// ```
    fn add(self, rhs: Self) -> Self::Output {
        let mut iter = self.0.0.into_iter().zip(rhs.0.0);
        MatrixMN(VecN(array::from_fn(|_| {
            let (l, r) = iter.next().unwrap();
            l + r
        })))
    }
}

impl<T, const M: usize, const N: usize> AddAssign for MatrixMN<T, M, N>
where
    T: AddAssign<T> + Add<T, Output = T> + Neg<Output = T> + Copy + Debug + Default,
{
    /// **Matrix**-`MatrixMN` `+=` operation.
    /// # Example
    /// ```rust
    /// use maeth::matrix::MatrixMN;
    /// let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
    /// let (g,h,i, j,k,l) = (7.0,8.0,9.0, 10.0,11.0,12.0);
    /// let arr_lhs: [[f32; 3]; 2] = [[a,b,c],
    ///                               [d,e,f]];
    /// let arr_rhs: [[f32; 3]; 2] = [[g,h,i],
    ///                               [j,k,l]];
    /// let mut mat_lhs = MatrixMN::from(arr_lhs);
    /// let mat_rhs = MatrixMN::from(arr_rhs);
    /// mat_lhs += mat_rhs;
    /// assert_eq!(&mat_lhs.0.0[0].0, &[a+g, b+h, c+i]);
    /// assert_eq!(&mat_lhs.0.0[1].0, &[d+j, e+k, f+l]);
    /// ```
    fn add_assign(&mut self, rhs: Self) {
        for (i, r) in self.0.0.iter_mut().enumerate() {
            let _ = r.zip_assign(&rhs.0.0[i], |a, b| *a += b);
        }
    }
}

impl<T, const M: usize, const N: usize> Sub for MatrixMN<T, M, N>
where
    T: Sub<T, Output = T> + Neg<Output = T> + Copy + Debug + Default,
{
    type Output = Self;
    /// **Matrix**-`MatrixMN` `+` operation.
    /// # Example
    /// ```rust
    /// use maeth::matrix::MatrixMN;
    /// let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
    /// let (g,h,i, j,k,l) = (7.0,8.0,9.0, 10.0,11.0,12.0);
    /// let arr_lhs: [[f32; 3]; 2] = [[a,b,c],
    ///                               [d,e,f]];
    /// let arr_rhs: [[f32; 3]; 2] = [[g,h,i],
    ///                               [j,k,l]];
    /// let mat_lhs = MatrixMN::from(arr_lhs);
    /// let mat_rhs = MatrixMN::from(arr_rhs);
    /// let matrix_diff = mat_lhs - mat_rhs;
    /// assert_eq!(&matrix_diff.0.0[0].0, &[a-g, b-h, c-i]);
    /// assert_eq!(&matrix_diff.0.0[1].0, &[d-j, e-k, f-l]);
    /// ```
    fn sub(self, rhs: Self) -> Self::Output {
        let mut iter = self.0.0.into_iter().zip(rhs.0.0);
        MatrixMN(VecN(array::from_fn(|_| {
            let (l, r) = iter.next().unwrap();
            l - r
        })))
    }
}
impl<T, const M: usize, const N: usize> SubAssign for MatrixMN<T, M, N>
where
    T: SubAssign<T> + Sub<T, Output = T> + Neg<Output = T> + Copy + Debug + Default,
{
    /// **Matrix**-`MatrixMN` `+=` operation.
    /// # Example
    /// ```rust
    /// use maeth::matrix::MatrixMN;
    /// let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
    /// let (g,h,i, j,k,l) = (7.0,8.0,9.0, 10.0,11.0,12.0);
    /// let arr_lhs: [[f32; 3]; 2] = [[a,b,c],
    ///                               [d,e,f]];
    /// let arr_rhs: [[f32; 3]; 2] = [[g,h,i],
    ///                               [j,k,l]];
    /// let mut mat_lhs = MatrixMN::from(arr_lhs);
    /// let mat_rhs = MatrixMN::from(arr_rhs);
    /// mat_lhs -= mat_rhs;
    /// assert_eq!(&mat_lhs.0.0[0].0, &[a-g, b-h, c-i]);
    /// assert_eq!(&mat_lhs.0.0[1].0, &[d-j, e-k, f-l]);
    /// ```
    fn sub_assign(&mut self, rhs: Self) {
        for (i, r) in self.0.0.iter_mut().enumerate() {
            let _ = r.zip_assign(&rhs.0.0[i], |a, b| *a -= b);
        }
    }
}

impl<T, const M: usize, const N: usize> Neg for MatrixMN<T, M, N>
where
    T: Neg<Output = T> + Copy + Debug + Default,
{
    type Output = Self;
    /// `VecN` _Unary_ `-` operation.
    /// # Example
    /// ```rust
    /// use maeth::matrix::MatrixMN;
    /// let (a,b,c, d,e,f) = (1f32,2f32,3f32, 4f32,5f32,6f32);
    /// let arr_lhs: [[f32; 3]; 2] = [[a,b,c],
    ///                               [d,e,f]];
    /// let mat_lhs = MatrixMN::from(arr_lhs);
    /// let matrix_neg = -mat_lhs;
    /// assert_eq!(&matrix_neg.0.0[0].0, &[-a,-b,-c]);
    /// assert_eq!(&matrix_neg.0.0[1].0, &[-d,-e,-f]);
    /// ```
    fn neg(self) -> Self::Output {
        let mut iter = self.0.0.into_iter();
        MatrixMN(VecN(array::from_fn(|_| {
            let l = iter.next().unwrap();
            -l
        })))
    }
}

impl<const M: usize, const N: usize> Mul<f32> for MatrixMN<f32, M, N> {
    type Output = Self;
    /// **scalar** `VecN` `*` operation.
    /// # Example
    /// ```rust
    /// use maeth::matrix::MatrixMN;
    /// let (a,b,c, d,e,f, g) = (1f32,2f32,3f32, 4f32,5f32,6f32, 7f32);
    /// let arr_lhs: [[f32; 3]; 2] = [[a,b,c],
    ///                               [d,e,f]];
    /// let mat_lhs = MatrixMN::from(arr_lhs);
    /// let matrix_prod = mat_lhs * g;
    /// assert_eq!(&matrix_prod.0.0[0].0, &[a*g, b*g, c*g]);
    /// assert_eq!(&matrix_prod.0.0[1].0, &[d*g, e*g, f*g]);
    /// ```
    fn mul(self, scalar: f32) -> Self::Output {
        let mut iter = self.0.0.into_iter();
        MatrixMN(VecN(array::from_fn(|_| {
            let l = iter.next().unwrap();
            l * scalar
        })))
    }
}
impl<const M: usize, const N: usize> Mul<f64> for MatrixMN<f64, M, N> {
    type Output = Self;
    /// **scalar** `VecN` `*` operation.
    /// # Example
    /// ```rust
    /// use maeth::matrix::MatrixMN;
    /// let (a,b,c, d,e,f, g) = (1f64,2f64,3f64, 4f64,5f64,6f64, 7f64);
    /// let arr_lhs: [[f64; 3]; 2] = [[a,b,c],
    ///                               [d,e,f]];
    /// let mat_lhs = MatrixMN::from(arr_lhs);
    /// let matrix_prod = mat_lhs * g;
    /// assert_eq!(&matrix_prod.0.0[0].0, &[a*g, b*g, c*g]);
    /// assert_eq!(&matrix_prod.0.0[1].0, &[d*g, e*g, f*g]);
    /// ```
    fn mul(self, scalar: f64) -> Self::Output {
        let mut iter = self.0.0.into_iter();
        MatrixMN(VecN(array::from_fn(|_| {
            let l = iter.next().unwrap();
            l * scalar
        })))
    }
}

// TODO: impl **Transpose** and **conjugate transpose**

// TODO: write helper-function, rearranging layout from `[[row] col]` -> `[row [col]]`

impl<T, const M: usize, const N: usize> Mul for MatrixMN<T, M, N>
where
    T: Mul<T, Output = T> + Neg<Output = T> + Copy + Debug + Default,
{
    type Output = Self;
    /// **Matrix**-`MatrixMN` `*` operation.
    /// _Matrix-multiplication_ does not behave like _scalar-multiplication_,
    /// where one trait is that $ Lm * Rm != Rm * Lm $ (not _commutative_)
    ///
    /// Because `rhs` need to be `Self`, this will probably function as
    /// $ A * B^T $, where B is auto _transposed_?
    /// **Alternative**, it could work as the cases
    /// where _M_ and _N_ are equal for $A$ and $B$
    ///
    /// # Example
    /// // ```rust
    /// // use maeth::matrix::MatrixMN;
    /// // let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
    /// // let (g,h,i, j,k,l) = (7.0,8.0,9.0, 10.0,11.0,12.0);
    /// // let arr_lhs: [[f32; 3]; 2] = [[a,b,c],
    /// //                               [d,e,f]];
    /// // let arr_rhs: [[f32; 3]; 2] = [[g,h,i],
    /// //                               [j,k,l]];
    /// // let mat_lhs = MatrixMN::from(arr_lhs);
    /// // let mat_rhs = MatrixMN::from(arr_rhs);
    /// // let matrix_diff = mat_lhs - mat_rhs;
    /// // assert_eq!(&matrix_diff.0.0[0].0, &[a-g, b-h, c-i]);
    /// // assert_eq!(&matrix_diff.0.0[1].0, &[d-j, e-k, f-l]);
    /// // ```
    // TODO: It is time for matrix-multiplication. Fuck my life.
    fn mul(self, rhs: Self) -> Self::Output {
        todo!();
    }
}
