//! Linear-algebra, matrices, and shiit.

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
/// Decided to use a mix, where the inner rows are `VecN`, and collected in an array.
#[derive(Debug)]
pub struct MatrixMN<T, const M: usize, const N: usize>(pub [VecN<T, N>; M]);

impl<T, const M: usize, const N: usize> MatrixMN<T, M, N> {
    pub fn new(m: [VecN<T, N>; M]) -> Self {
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
    /// assert_eq!(&matrix.0[0].0, &[a,b,c]);
    /// assert_eq!(&matrix.0[1].0, &[d,e,f]);
    /// ```
    fn from(arr: [[T; N]; M]) -> Self {
        let mut iter = arr.into_iter();
        MatrixMN(array::from_fn(|_| VecN(iter.next().unwrap())))
    }
}

impl<T, const L: usize> From<VecN<T, L>> for MatrixMN<T, 1, L>
where
    T: Debug,
{
    /// Create a matrix(-vector) from a `VecN`
    /// # Example
    /// ```rust
    /// use maeth::matrix::MatrixMN;
    /// let (a,b,c,d) = (1f32,2f32,3f32,4f32);
    /// let v: [[f32; 4]; 1] = [[a,b,c,d]];
    /// let mat_v = MatrixMN::from(v);
    /// assert_eq!(&mat_v.0[0].0, &[a,b,c,d]);
    /// ```
    fn from(v: VecN<T, L>) -> Self {
        MatrixMN([v])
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
    /// assert_eq!(&matrix_sum.0[0].0, &[a+g, b+h, c+i]);
    /// assert_eq!(&matrix_sum.0[1].0, &[d+j, e+k, f+l]);
    /// ```
    fn add(self, rhs: Self) -> Self::Output {
        let mut iter = self.0.into_iter().zip(rhs.0);
        MatrixMN(array::from_fn(|_| {
            let (l, r) = iter.next().unwrap();
            l + r
        }))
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
    /// assert_eq!(&mat_lhs.0[0].0, &[a+g, b+h, c+i]);
    /// assert_eq!(&mat_lhs.0[1].0, &[d+j, e+k, f+l]);
    /// ```
    fn add_assign(&mut self, rhs: Self) {
        for (i, r) in self.0.iter_mut().enumerate() {
            let _ = r.zip_assign(&rhs.0[i], |a, b| *a += b);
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
    /// assert_eq!(&matrix_diff.0[0].0, &[a-g, b-h, c-i]);
    /// assert_eq!(&matrix_diff.0[1].0, &[d-j, e-k, f-l]);
    /// ```
    fn sub(self, rhs: Self) -> Self::Output {
        let mut iter = self.0.into_iter().zip(rhs.0);
        MatrixMN(array::from_fn(|_| {
            let (l, r) = iter.next().unwrap();
            l - r
        }))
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
    /// assert_eq!(&mat_lhs.0[0].0, &[a-g, b-h, c-i]);
    /// assert_eq!(&mat_lhs.0[1].0, &[d-j, e-k, f-l]);
    /// ```
    fn sub_assign(&mut self, rhs: Self) {
        for (i, r) in self.0.iter_mut().enumerate() {
            let _ = r.zip_assign(&rhs.0[i], |a, b| *a -= b);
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
    /// assert_eq!(&matrix_neg.0[0].0, &[-a,-b,-c]);
    /// assert_eq!(&matrix_neg.0[1].0, &[-d,-e,-f]);
    /// ```
    fn neg(self) -> Self::Output {
        let mut iter = self.0.into_iter();
        MatrixMN(array::from_fn(|_| {
            let l = iter.next().unwrap();
            -l
        }))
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
    /// assert_eq!(&matrix_prod.0[0].0, &[a*g, b*g, c*g]);
    /// assert_eq!(&matrix_prod.0[1].0, &[d*g, e*g, f*g]);
    /// ```
    fn mul(self, scalar: f32) -> Self::Output {
        let mut iter = self.0.into_iter();
        MatrixMN(array::from_fn(|_| {
            let l = iter.next().unwrap();
            l * scalar
        }))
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
    /// assert_eq!(&matrix_prod.0[0].0, &[a*g, b*g, c*g]);
    /// assert_eq!(&matrix_prod.0[1].0, &[d*g, e*g, f*g]);
    /// ```
    fn mul(self, scalar: f64) -> Self::Output {
        let mut iter = self.0.into_iter();
        MatrixMN(array::from_fn(|_| {
            let l = iter.next().unwrap();
            l * scalar
        }))
    }
}

impl<T, const M: usize, const N: usize> MatrixMN<T, M, N>
where
    T: Copy,
{
    /// Get the **Transpose** of the matrix.
    /// Using transpose twice on the same value will return original.
    /// $ (`AxB`)^t == `BxA` $
    /// $ ((`AxB`)^t)^t == `AxB` $
    /// $$
    /// (\[\[1, 2, 3 \],
    ///  \[  0,-6, 7 \]\])^t ==
    /// \[\[ 1, 0 \],
    ///  \[  2,-6 \],
    ///  \[  3, 7 \]\]
    /// $$
    ///
    /// # Example
    /// ```rust
    /// use maeth::{matrix::MatrixMN, vector::VecN};
    /// let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
    /// let arr_arr: [[f32; 3]; 2] = [[ a, b, c ],
    ///                               [ d, e, f ]];
    /// let matrix = MatrixMN::from(arr_arr);
    /// assert_eq!(&matrix.0[0].0, &[a,b,c]);
    /// assert_eq!(&matrix.0[1].0, &[d,e,f]);
    /// let matrix_tr = matrix.trans();
    /// assert_eq!(&matrix_tr.0[0].0, &[a,d]);
    /// assert_eq!(&matrix_tr.0[1].0, &[b,e]);
    /// assert_eq!(&matrix_tr.0[2].0, &[c,f]);
    /// let matrix_tr_tr = matrix_tr.trans(); // back to original
    /// assert_eq!(&matrix_tr_tr.0[0].0, &[a,b,c]);
    /// assert_eq!(&matrix_tr_tr.0[1].0, &[d,e,f]);
    /// ```
    pub fn trans(&self) -> MatrixMN<T, N, M> {
        MatrixMN(array::from_fn(|i| VecN(array::from_fn(|j| self.0[j].0[i]))))
    }
}

// NOTE Matrix multiplication
impl<T, const M: usize, const N: usize, const P: usize> Mul<MatrixMN<T, N, P>> for MatrixMN<T, M, N>
where
    T: Copy + Debug + Default + Add<T, Output = T> + Mul<Output = T> + AddAssign<T>,
{
    type Output = MatrixMN<T, M, P>;
    /// **Matrix**-`MatrixMN` _Matrix-multiplication_
    /// Dimensions: $ `(MxN)` * `(NxP)` => `(MxP)` $
    /// Can also think: $ ☝️x🫸 * 🫷x👉 => ☝️x👉 $,
    ///   where middle hands must fit and clap.
    ///
    /// For a $`AxB` * `CxD`$ multiplication, valid dimensions are:
    /// $$
    /// 1 =< A
    /// 1 =< B == C
    /// 1 =< D
    /// $$
    /// In this function, _type-parameters_ implies these rules.
    ///
    /// Coordinates: x y     (first → then ↑)
    /// Row-Columns: row col (first ↑ then →)
    /// ... makes sense ...
    ///
    /// # Example
    /// ```rust
    /// use maeth::matrix::MatrixMN;
    /// let (a,b,c , d,e,f) = (1.0,2.0,3.0  ,   4.0,5.0,6.0);
    /// let (g,h, i,j, k,l) = (7.0,8.0, 9.0,10.0, 11.0,12.0);
    /// let arr_lhs: [[f32; 3]; 2] = [[a,b,c],
    ///                               [d,e,f]];
    /// let mat_lhs = MatrixMN::from(arr_lhs); // 2x3 matrix
    ///
    /// let arr_rhs: [[f32; 2]; 3] = [[g,h],
    ///                               [i,j],
    ///                               [k,l]];
    /// let mat_rhs = MatrixMN::from(arr_rhs); // 3x2 matrix
    ///
    /// let matrix_prod = mat_lhs * mat_rhs;   // becomes a 2x2 matrix
    /// let (ag_bi_ck, ah_bj_cl) = (a*g+b*i+c*k, a*h+b*j+c*l);
    /// assert_eq!(&matrix_prod.0[0].0, &[ag_bi_ck, ah_bj_cl]);
    /// let (dg_ei_fk, dh_ej_fl) = (d*g+e*i+f*k, d*h+e*j+f*l);
    /// assert_eq!(&matrix_prod.0[1].0, &[dg_ei_fk, dh_ej_fl]);
    ///
    /// let (x,y) = (6f32, 7f32);
    /// let v = MatrixMN::from([[x,y]]);     // Vector LARPing as a 1x2 matrix
    /// let matrix_prod_v = v * matrix_prod; // becomes a 1x2 matrix
    /// assert_eq!(&matrix_prod_v.0[0].0, &[x*ag_bi_ck+y*dg_ei_fk, x*ah_bj_cl+y*dh_ej_fl]);
    /// ```
    fn mul(self, rhs: MatrixMN<T, N, P>) -> Self::Output {
        MatrixMN(array::from_fn(|i| {
            VecN(array::from_fn(|j| {
                let mut acc = T::default();
                for k in 0..N {
                    acc += self.0[i].0[k] * rhs.0[k].0[j];
                }
                acc
            }))
        }))
    }
}
