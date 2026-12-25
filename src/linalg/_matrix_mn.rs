//! Linear-algebra, matrices, and shiit.
//!
//! # NOTE:
//! - old, prefer `super::matrix`
//!
//! # TODO:
//! - [ ] Change base T required trait to `From<f32>` (floating-numbers).

use std::{
    array,
    fmt::{self, Debug},
    iter::Sum,
    ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign},
};

use crate::linalg::vector::{self, VecN};

/// A Math-`Matrix`, of type `T`,
/// with `M` _rows_ (height), `N` _columns_ (width).
/// See [wikipedia's explanation](https://en.wikipedia.org/wiki/Matrix_(mathematics))
///
/// Uses `maeth::linalg::vector::VecN`, as it already impl a lot of `std::ops`.
/// Alt without: `pub struct MatrixMN<T, const M: usize, const N: usize>(pub [[T; N]; M]);`
/// Decided to use a mix, where the inner rows are `VecN`, and collected in an array.
///
/// Recommend to have `T` by one of the _primitive number-types_.
#[derive(Debug)]
pub struct MatrixMN<T: From<f32>, const M: usize, const N: usize>(pub [VecN<T, N>; M]);

impl<T, const M: usize, const N: usize> MatrixMN<T, M, N>
where
    T: Copy + From<f32>,
{
    pub fn new(m: [VecN<T, N>; M]) -> Self {
        Self(m)
    }

    pub fn get(&self, row: usize, col: usize) -> T {
        self.0[row].0[col]
    }
}

impl<T: fmt::Display + From<f32>, const M: usize, const N: usize> fmt::Display
    for MatrixMN<T, M, N>
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for i in 0..M {
            write!(f, "[")?;
            for j in 0..N {
                write!(f, "\t{:<8.2}", self.0[i].0[j])?;
            }
            write!(f, "\t],\n ")?;
        }
        write!(f, "\r]")
    }
}

/// Create a matrix from an _array_ of `N`-sized `T`-_arrays_.
///
/// # Example
/// ```rust
/// use maeth::linalg::matrix_mn::{self,MatrixMN};
/// let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
/// let m = matrix_mn::from_arr([[a,b,c],
///                           [d,e,f]]);
/// assert_eq!(&m.0[0].0, &[a,b,c]);
/// assert_eq!(&m.0[1].0, &[d,e,f]);
/// ```
pub fn from_arr<T: From<f32>, const N: usize, const M: usize>(
    arr: [[T; N]; M],
) -> MatrixMN<T, M, N> {
    MatrixMN(arr.map(|row| VecN(row)))
}
impl<T: From<f32> + Copy, const M: usize, const N: usize> From<[[T; N]; M]> for MatrixMN<T, M, N> {
    fn from(arr: [[T; N]; M]) -> Self {
        MatrixMN(array::from_fn(|i| VecN(arr[i])))
    }
}
macro_rules! impl_from_non_float {
    ($($t:ty),* $(,)?) => {
        $(
            impl<const M: usize, const N: usize> From<[[$t; N]; M]> for MatrixMN<f64, M, N> {
                fn from(arr: [[$t; N]; M]) -> Self {
                    MatrixMN(array::from_fn(|i| {
                        VecN(array::from_fn(|j| f64::from(arr[i][j])))
                    }))
                }
            }
        )*
    };
}
impl_from_non_float!(u32, i32);

/// Create a matrix(-vector) from a `VecN`
///
/// # Example
/// ```rust
/// use maeth::linalg::matrix_mn::MatrixMN;
/// let (a,b,c,d) = (1f32,2f32,3f32,4f32);
/// let v: [[f32; 4]; 1] = [[a,b,c,d]];
/// let mat_v = MatrixMN::from(v);
/// assert_eq!(&mat_v.0[0].0, &[a,b,c,d]);
/// ```
pub fn from_vec_n<T: From<f32>, const L: usize>(v: VecN<T, L>) -> MatrixMN<T, 1, L> {
    MatrixMN([v])
}
impl<T: From<f32>, const L: usize> From<VecN<T, L>> for MatrixMN<T, 1, L> {
    fn from(v: VecN<T, L>) -> Self {
        from_vec_n(v)
    }
}

impl<T: From<f32>, const M: usize, const N: usize> From<MatrixMN<T, M, N>> for Vec<[T; N]> {
    fn from(value: MatrixMN<T, M, N>) -> Self {
        let mut out = Vec::new();
        for i in value.0 {
            out.push(i.0);
        }
        out
    }
}
impl<T: From<f32>, const M: usize, const N: usize> From<MatrixMN<T, M, N>> for [VecN<T, N>; M] {
    fn from(value: MatrixMN<T, M, N>) -> Self {
        value.0
    }
}
impl<T, const M: usize, const N: usize> From<MatrixMN<T, M, N>> for [[T; N]; M]
where
    T: From<f32>,
    [T; N]: Copy,
{
    fn from(value: MatrixMN<T, M, N>) -> Self {
        array::from_fn(|i| value.0[i].0)
    }
}

/// `MatrixMN` addition (`+`)
///
/// Can also use `mat_lhs + mat_rhs`.
///
/// # Example
/// ```rust
/// use maeth::linalg::matrix_mn::{self, MatrixMN};
/// let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
/// let (g,h,i, j,k,l) = (7.0,8.0,9.0, 10.0,11.0,12.0);
/// let arr_lhs: [[f32; 3]; 2] = [[a,b,c],
///                               [d,e,f]];
/// let arr_rhs: [[f32; 3]; 2] = [[g,h,i],
///                               [j,k,l]];
/// let mat_lhs = MatrixMN::from(arr_lhs);
/// let mat_rhs = MatrixMN::from(arr_rhs);
/// let matrix_sum = matrix_mn::plus(&mat_lhs, &mat_rhs);
/// assert_eq!(&matrix_sum.0[0].0, &[a+g, b+h, c+i]);
/// assert_eq!(&matrix_sum.0[1].0, &[d+j, e+k, f+l]);
/// ```
pub fn plus<T, const M: usize, const N: usize>(
    lhs: &MatrixMN<T, M, N>,
    rhs: &MatrixMN<T, M, N>,
) -> MatrixMN<T, M, N>
where
    T: From<f32> + Add<T, Output = T> + Neg<Output = T> + Copy + Debug,
{
    MatrixMN(array::from_fn(|i| lhs.0[i] + rhs.0[i]))
}
impl<T, const M: usize, const N: usize> Add for MatrixMN<T, M, N>
where
    T: From<f32> + Add<T, Output = T> + Neg<Output = T> + Copy + Debug,
{
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        plus(&self, &rhs)
    }
}

/// `MatrixMN` increment `+=`.
///
/// Can also use `mat_lhs += mat_rhs`.
///
/// # Example
/// ```rust
/// use maeth::linalg::matrix_mn::{self, MatrixMN};
/// let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
/// let (g,h,i, j,k,l) = (7.0,8.0,9.0, 10.0,11.0,12.0);
/// let arr_lhs: [[f32; 3]; 2] = [[a,b,c],
///                               [d,e,f]];
/// let arr_rhs: [[f32; 3]; 2] = [[g,h,i],
///                               [j,k,l]];
/// let mut mat_lhs = MatrixMN::from(arr_lhs);
/// let mat_rhs = MatrixMN::from(arr_rhs);
/// matrix_mn::increment_by(&mut mat_lhs, &mat_rhs);
/// assert_eq!(&mat_lhs.0[0].0, &[a+g, b+h, c+i]);
/// assert_eq!(&mat_lhs.0[1].0, &[d+j, e+k, f+l]);
/// ```
pub fn increment_by<T, const M: usize, const N: usize>(
    lhs: &mut MatrixMN<T, M, N>,
    rhs: &MatrixMN<T, M, N>,
) where
    T: From<f32> + AddAssign<T> + Add<T, Output = T> + Neg<Output = T> + Copy + Debug,
{
    for (i, r) in lhs.0.iter_mut().enumerate() {
        let _ = r.zip_assign(&rhs.0[i], |a, b| *a += b);
    }
}
impl<T, const M: usize, const N: usize> AddAssign for MatrixMN<T, M, N>
where
    T: From<f32> + AddAssign<T> + Add<T, Output = T> + Neg<Output = T> + Copy + Debug,
{
    fn add_assign(&mut self, rhs: Self) {
        increment_by(self, &rhs);
    }
}

/// `MatrixMN` subtraction (`-`)
///
/// Can also use `mat_lhs - mat_rhs`.
///
/// **Matrix**-`MatrixMN` `-` operation.
/// Can also use `mat_lhs - mat_rhs`.
///
/// # Example
/// ```rust
/// use maeth::linalg::matrix_mn::{MatrixMN,minus};
///
/// let (a,b,c, d,e,f) = (1.0, 2.0, 3.0 , 4.0, 5.0, 6.0);
/// let (g,h,i, j,k,l) = (7.0, 8.0, 9.0 , 10.0,11.0,12.0);
///
/// let mat_lhs = MatrixMN::from([[a,b,c],
///                               [d,e,f]]);
/// let mat_rhs = MatrixMN::from([[g,h,i],
///                               [j,k,l]]);
///
/// let matrix_diff = minus(&mat_lhs, &mat_rhs); // Can also use `-`
/// assert_eq!(&matrix_diff.0[0].0, &[a-g, b-h, c-i]);
/// assert_eq!(&matrix_diff.0[1].0, &[d-j, e-k, f-l]);
/// ```
///
/// # Panics
/// `minus(lhs,rhs)` will panic if `lhs`|`rhs` matrices does NOT have matching dimensions.
pub fn minus<T, const M: usize, const N: usize>(
    lhs: &MatrixMN<T, M, N>,
    rhs: &MatrixMN<T, M, N>,
) -> MatrixMN<T, M, N>
where
    T: From<f32> + Sub<T, Output = T> + Neg<Output = T> + Copy + Debug,
{
    MatrixMN(array::from_fn(|i| lhs.0[i] - rhs.0[i]))
}
impl<T, const M: usize, const N: usize> Sub for MatrixMN<T, M, N>
where
    T: From<f32> + Sub<T, Output = T> + Neg<Output = T> + Copy + Debug,
{
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        minus(&self, &rhs)
    }
}

/// `MatrixMN` decrement (`-=`).
///
/// Can also use `mat_lhs += scalar`.
///
/// # Example
/// ```rust
/// use maeth::linalg::matrix_mn::MatrixMN;
///
/// let (a,b,c, d,e,f) = (1.0, 2.0, 3.0 , 4.0, 5.0, 6.0);
/// let (g,h,i, j,k,l) = (7.0, 8.0, 9.0 , 10.0,11.0,12.0);
///
/// let mut mat_lhs = MatrixMN::from([[a, b, c],
///                                   [d, e, f]]);
/// let mat_rhs = MatrixMN::from([[g, h, i],
///                               [j, k, l]]);
/// mat_lhs -= mat_rhs;
/// assert_eq!(&mat_lhs.0[0].0, &[a-g, b-h, c-i]);
/// assert_eq!(&mat_lhs.0[1].0, &[d-j, e-k, f-l]);
/// ```
fn decrement_by<T, const M: usize, const N: usize>(
    lhs: &mut MatrixMN<T, M, N>,
    rhs: &MatrixMN<T, M, N>,
) where
    T: From<f32> + SubAssign<T> + Sub<T, Output = T> + Neg<Output = T> + Copy + Debug,
{
    for (i, r) in lhs.0.iter_mut().enumerate() {
        let _ = r.zip_assign(&rhs.0[i], |a, b| *a -= b);
    }
}
impl<T, const M: usize, const N: usize> SubAssign for MatrixMN<T, M, N>
where
    T: From<f32> + SubAssign<T> + Sub<T, Output = T> + Neg<Output = T> + Copy + Debug,
{
    fn sub_assign(&mut self, rhs: Self) {
        decrement_by(self, &rhs);
    }
}

impl<T, const M: usize, const N: usize> Neg for MatrixMN<T, M, N>
where
    T: From<f32> + Neg<Output = T> + Copy + Debug + Default,
{
    type Output = Self;
    /// `VecN` _Unary_ `-` operation.
    ///
    /// # Example
    /// ```rust
    /// use maeth::linalg::matrix_mn::MatrixMN;
    ///
    /// let (a,b,c, d,e,f) = (1f32,2f32,3f32, 4f32,5f32,6f32);
    /// let mat_lhs = MatrixMN::from([[a,b,c],
    ///                               [d,e,f]]);
    /// let matrix_neg = -mat_lhs;
    /// assert_eq!(&matrix_neg.0[0].0, &[-a,-b,-c]);
    /// assert_eq!(&matrix_neg.0[1].0, &[-d,-e,-f]);
    /// ```
    fn neg(self) -> Self::Output {
        MatrixMN(array::from_fn(|i| -self.0[i]))
    }
}

/// `MatrixMN` **scalar** multiplication (`*`)
///
/// Can also use `mat_lhs * scalar`.
///
/// # Example
/// ```rust
/// use maeth::linalg::matrix_mn::{self,MatrixMN};
///
/// let (a,b,c, d,e,f, g) = (1.0,2.0,3.0, 4.0,5.0,6.0, 7.0);
/// let mat_lhs = MatrixMN::from([[a,b,c],
///                               [d,e,f]]);
///
/// let matrix_prod = matrix_mn::scalar_mul(&mat_lhs, g);
/// assert_eq!(&matrix_prod.0[0].0, &[a*g, b*g, c*g]);
/// assert_eq!(&matrix_prod.0[1].0, &[d*g, e*g, f*g]);
/// ```
pub fn scalar_mul<T, const M: usize, const N: usize>(
    lhs: &MatrixMN<T, M, N>,
    scalar: T,
) -> MatrixMN<T, M, N>
where
    T: From<f32> + Mul<T, Output = T> + Debug + Copy,
{
    MatrixMN(array::from_fn(|i| vector::scalar_mul(&lhs.0[i], scalar)))
}
macro_rules! impl_scalar_mul {
    ($($t:ty),* $(,)?) => {
        $(
            impl<const M: usize, const N: usize> Mul<$t> for MatrixMN<$t, M, N> {
                type Output = Self;
                fn mul(self, scalar: $t) -> Self::Output {
                    scalar_mul(&self, scalar)
                }
            }
        )*
    };
}
impl_scalar_mul!(f32, f64);

/// Get the **Transpose** of the matrix.
/// Using transpose twice on the same value will return original.
/// $ (`AxB`)^t == `BxA` $
/// $ ((`AxB`)^t)^t == `AxB` $
/// $$
/// `([[1, 2, 3 ]`,
///  `[ 0,-6, 7 ]])^t` ==
/// `[[ 1, 0 ]`,
///  `[ 2,-6 ]`,
///  `[ 3, 7 ]]`
/// $$
///
/// # Example
/// ```rust
/// use maeth::linalg::{matrix_mn::MatrixMN, vector::VecN};
///
/// let (a,b,c, d,e,f) = (1.0,2.0,3.0, 4.0,5.0,6.0);
/// let matrix = MatrixMN::from([[ a, b, c ],
///                              [ d, e, f ]]);
/// assert_eq!(&matrix.0[0].0, &[a,b,c]);
/// assert_eq!(&matrix.0[1].0, &[d,e,f]);
///
/// let matrix_tr = matrix.trans(); // 3x2 matrix
/// assert_eq!(&matrix_tr.0[0].0, &[a,d]);
/// assert_eq!(&matrix_tr.0[1].0, &[b,e]);
/// assert_eq!(&matrix_tr.0[2].0, &[c,f]);
///
/// let matrix_tr_tr = matrix_tr.trans(); // 2x3 matrix (original)
/// assert_eq!(&matrix_tr_tr.0[0].0, &[a,b,c]);
/// assert_eq!(&matrix_tr_tr.0[1].0, &[d,e,f]);
/// ```
pub fn get_trans<T: From<f32> + Copy, const N: usize, const M: usize>(
    matrix: &MatrixMN<T, N, M>,
) -> MatrixMN<T, M, N> {
    MatrixMN(array::from_fn(|i| {
        VecN(array::from_fn(|j| matrix.0[j].0[i]))
    }))
}
impl<T, const M: usize, const N: usize> MatrixMN<T, N, M>
where
    T: From<f32> + Copy,
{
    pub fn trans(&self) -> MatrixMN<T, M, N> {
        get_trans(self)
    }
}

/// Matrix multiplication (`*`)
///
/// Can also use `mat_lhs * mat_rhs`.
///
/// **Matrix**-`MatrixMN` _Matrix-multiplication_
/// Dimensions: $ `(MxN)` * `(NxP)` => `(MxP)` $
/// Can also think: $ ☝️x🫸 * 🫷x👉 => ☝️x👉 $,
///   where middle hands must fit and clap.
///
/// For a $`AxB` * `CxD`$ multiplication, valid dimensions are:
/// $$
/// `1 =< A`
/// `1 =< B == C`
/// `1 =< D`
/// $$
/// In this function, _type-parameters_ implies these rules.
///
/// Coordinates: x y     (first → then ↑)
/// Row-Columns: row col (first ↑ then →)
/// ... makes sense ...
///
/// # Example
/// ```rust
/// use maeth::linalg::matrix_mn::{MatrixMN, matrix_mul};
/// let (a,b,c , d,e,f) = (1.0,2.0,3.0  ,   4.0,5.0,6.0);
/// let (g,h, i,j, k,l) = (7.0,8.0, 9.0,10.0, 11.0,12.0);
///
/// let matrix_lhs = MatrixMN::from([[a,b,c], // 2x3 matrix
///                                  [d,e,f]]);
/// let matrix_rhs = MatrixMN::from([[g,h],   // 3x2 matrix
///                                  [i,j],
///                                  [k,l]]);
/// let matrix_prod = matrix_mul(&matrix_lhs, &matrix_rhs); // 2x2 matrix. Can also use `*`
///
/// let (ag_bi_ck, ah_bj_cl) = (a*g + b*i + c*k , a*h + b*j + c*l);
/// assert_eq!(&matrix_prod.0[0].0, &[ag_bi_ck  , ah_bj_cl]);
/// let (dg_ei_fk, dh_ej_fl) = (d*g + e*i + f*k , d*h + e*j + f*l);
/// assert_eq!(&matrix_prod.0[1].0, &[dg_ei_fk  , dh_ej_fl]);
///
/// let (x,y) = (6f32, 7f32);            // Can mix number-types.
/// let v = MatrixMN::from([[x,y]]);     // Vector LARPing as a 1x2 matrix
/// let matrix_prod_v = v * matrix_prod; // becomes a 1x2 matrix
/// assert_eq!(&matrix_prod_v.0[0].0, &[x*ag_bi_ck+y*dg_ei_fk, x*ah_bj_cl+y*dh_ej_fl]);
/// ```
pub fn matrix_mul<T, const M: usize, const N: usize, const P: usize>(
    lhs: &MatrixMN<T, M, N>,
    rhs: &MatrixMN<T, N, P>,
) -> MatrixMN<T, M, P>
where
    T: From<f32> + Copy + Mul<Output = T> + Sum<T>,
{
    MatrixMN(array::from_fn(|i| {
        VecN(array::from_fn(|j| {
            (0..N).map(|k| lhs.0[i].0[k] * rhs.0[k].0[j]).sum()
        }))
    }))
}
impl<T, const M: usize, const N: usize, const P: usize> Mul<MatrixMN<T, N, P>> for MatrixMN<T, M, N>
where
    T: From<f32> + Copy + Add<T, Output = T> + Mul<Output = T> + AddAssign<T> + Sum,
{
    type Output = MatrixMN<T, M, P>;
    fn mul(self, rhs: MatrixMN<T, N, P>) -> Self::Output {
        matrix_mul(&self, &rhs)
    }
}

// ============ 3D Matrix ================

/// x-axis rotation matrix
#[must_use]
pub fn rotation_x<T>(theta: f32) -> MatrixMN<T, 3, 3>
where
    T: Copy + Mul<Output = T> + Sum<T> + From<f32>,
{
    MatrixMN::from([
        [T::from(1f32), T::from(0f32), T::from(0f32)],
        [T::from(0f32), T::from(theta.cos()), T::from(-theta.sin())],
        [T::from(0f32), T::from(theta.sin()), T::from(theta.cos())],
    ])
}
/// y-axis rotation matrix
#[must_use]
pub fn rotation_y<T>(theta: f32) -> MatrixMN<T, 3, 3>
where
    T: From<f32> + Copy + Mul<Output = T> + Sum<T> + From<f32>,
{
    MatrixMN::from([
        [T::from(theta.cos()), T::from(0f32), T::from(theta.sin())],
        [T::from(0f32), T::from(1f32), T::from(0f32)],
        [T::from(-theta.sin()), T::from(0f32), T::from(theta.cos())],
    ])
}
/// z-axis rotation matrix
#[must_use]
pub fn rotation_z<T>(theta: f32) -> MatrixMN<T, 3, 3>
where
    T: From<f32> + Copy + Mul<Output = T> + Sum<T> + From<f32>,
{
    MatrixMN::from([
        [T::from(theta.cos()), T::from(-theta.sin()), T::from(0f32)],
        [T::from(theta.sin()), T::from(theta.cos()), T::from(0f32)],
        [T::from(0f32), T::from(0f32), T::from(1f32)],
    ])
}

/// Rotate a `3xP` matrix
///
/// Calculates from right -> left
/// $` Rx * (Ry * (Rz * rhs)) `$
///
/// Will pre-calculate the trigonometry.
/// Useful if you calculate many different points with the same angle.
/// See [wikipedia: rotation matrix](https://en.wikipedia.org/wiki/Rotation_matrix)
///
/// # Example
/// ```rust
/// use maeth::linalg::matrix_mn::{self, MatrixMN};
/// use std::f32::consts::PI;
///
/// let [rads_x, rads_y, rads_z] = [PI / 2f32, PI / 2f32, PI / 2f32];
/// const P: usize = 1; // column length of input/resulting matrix. Can write it inline
///
/// let rhs: MatrixMN<f64, 3, P> = MatrixMN::from([[1_f64], [2_f64], [3_f64]]);
///
/// let rot /* closure */ = matrix_mn::rotate_3d_col(&rhs, rads_x, rads_y, rads_z);
/// // == [[3.0], [2.0], [-1.0]]
/// assert!((rot.get(0,0)-3.0).abs() < 1e-6);
/// assert!((rot.get(1,0)+2.0).abs() < 1e-6);
/// assert!((rot.get(2,0)-1.0).abs() < 1e-6);
///
/// let rot /* closure */ = matrix_mn::rotate_3d_col(&rhs, rads_x, rads_y, rads_z);
/// // == [[-1.0], [2.0], [-3.0]]
/// assert!((rot.get(0,0)-3.0).abs() < 1e-6);
/// assert!((rot.get(1,0)+2.0).abs() < 1e-6);
/// assert!((rot.get(2,0)-1.0).abs() < 1e-6);
/// ```
pub fn rotate_3d_col<T, const P: usize>(
    rhs: &MatrixMN<T, 3, P>,
    theta_x: f32,
    theta_y: f32,
    theta_z: f32,
) -> MatrixMN<T, 3, P>
where
    T: Copy + Mul<Output = T> + Sum<T> + From<f32>,
{
    let rot_z = matrix_mul(&rotation_z(theta_z), rhs);
    let rot_y = matrix_mul(&rotation_y(theta_y), &rot_z);
    matrix_mul(&rotation_x(theta_x), &rot_y)
}

/// Rotate a `Px3` matrix
///
/// Calculates from left -> right
/// $` ((lhs * Rx) * Ry) * Rz) `$
///
/// Will pre-calculate the trigonometry.
/// Useful if you calculate many different points with the same angle.
/// See [wikipedia: rotation matrix](https://en.wikipedia.org/wiki/Rotation_matrix)
///
/// # Example
/// ```rust
/// use maeth::linalg::matrix_mn::{self, MatrixMN};
/// use std::f32::consts::PI;
///
/// let [rads_x, rads_y, rads_z] = [PI / 2f32, PI / 2f32, PI / 2f32];
/// const P: usize = 1; // column length of input/resulting matrix. Can write it inline
///
/// let lhs: MatrixMN<f64, P, 3> = MatrixMN::from([[1_f64, 2_f64, 3_f64]]);
///
/// let rot /* closure */ = matrix_mn::rotate_3d_row(&lhs, rads_x, rads_y, rads_z);
/// // == [[3.0], [2.0], [-1.0]]
/// assert!((rot.get(0,0)-3.0).abs() < 1e-6);
/// assert!((rot.get(0,1)+2.0).abs() < 1e-6);
/// assert!((rot.get(0,2)-1.0).abs() < 1e-6);
///
/// let rot /* closure */ = matrix_mn::rotate_3d_row(&lhs, rads_x, rads_y, rads_z);
/// // == [[-1.0], [2.0], [-3.0]]
/// assert!((rot.get(0,0)-3.0).abs() < 1e-6);
/// assert!((rot.get(0,1)+2.0).abs() < 1e-6);
/// assert!((rot.get(0,2)-1.0).abs() < 1e-6);
/// ```
pub fn rotate_3d_row<T, const P: usize>(
    lhs: &MatrixMN<T, P, 3>,
    theta_x: f32,
    theta_y: f32,
    theta_z: f32,
) -> MatrixMN<T, P, 3>
where
    T: Copy + Mul<Output = T> + Sum<T> + From<f32>,
{
    let rot_x = matrix_mul(lhs, &rotation_x(theta_x));
    let rot_y = matrix_mul(&rot_x, &rotation_y(theta_y));
    matrix_mul(&rot_y, &rotation_z(theta_z))
}

pub fn get_rotate_3d_col<T, const P: usize>(
    theta_x: f32,
    theta_y: f32,
    theta_z: f32,
) -> impl Fn(&MatrixMN<T, 3, P>) -> MatrixMN<T, 3, P>
where
    T: Copy + Mul<Output = T> + Sum<T> + From<f32>,
{
    let rot_x = rotation_x(theta_x);
    let rot_y = rotation_y(theta_y);
    let rot_z = rotation_z(theta_z);
    let rotation = matrix_mul(&rot_z, &matrix_mul(&rot_y, &rot_x));
    move |rhs| matrix_mul(&rotation, rhs)
}
pub fn get_rotate_3d_row<T, const P: usize>(
    theta_x: f32,
    theta_y: f32,
    theta_z: f32,
) -> impl Fn(&MatrixMN<T, P, 3>) -> MatrixMN<T, P, 3>
where
    T: Copy + Mul<Output = T> + Sum<T> + From<f32>,
{
    let rot_x = rotation_x(theta_x);
    let rot_y = rotation_y(theta_y);
    let rot_z = rotation_z(theta_z);
    let rotation = matrix_mul(&matrix_mul(&rot_x, &rot_y), &rot_z);
    move |lhs| matrix_mul(lhs, &rotation)
}

/// "_Cheat-ish_" function that simplify product of all 3 3D rotation matrices.
///
/// Input args are the `point` you want to be transformed, and pre-calculated $sinus$|$cosinus$
/// for each combination of angles(radians):`[x|y|z]` and `[.sin()|.cos()]`.
///
/// # Example
/// ```rust
/// use std::f32::consts::PI;
/// use maeth::linalg::matrix_mn;
///
/// let rads: [f32; 3] = [0.0, 0.0, PI / 2.0]; // rotate around z-axis
/// let sin_xyz = [ rads[0].sin(), rads[1].sin(), rads[2].sin() ];
/// let cos_xyz = [ rads[0].cos(), rads[1].cos(), rads[2].cos() ];
/// let mut point: [f32; 3] = [1.0, 2.0, 3.0];
///
/// let p2 = matrix_mn::rotate_3d_row_simplified(&point, &sin_xyz, &cos_xyz);
/// let zeroed = [p2.0[0]-2.0, p2.0[1]+1.0, p2.0[2]-3.0];
/// assert!(zeroed[0]<10e-6);
/// assert!(zeroed[1]<10e-6);
/// assert!(zeroed[2]<10e-6);
/// ```
#[rustfmt::skip]
pub fn rotate_3d_row_simplified<T>(
    point: &[T; 3],
    sin_xyz: &[T; 3],
    cos_xyz: &[T; 3],
) -> VecN<T, 3>
where
    T: From<f32> + Mul<T, Output = T> + Sub<T, Output = T> + Add<T, Output = T> + Copy,
{
    VecN([
          point[1] * sin_xyz[0] * sin_xyz[1] * cos_xyz[2] -
          point[2] * cos_xyz[0] * sin_xyz[1] * cos_xyz[2] +
          point[1] * cos_xyz[0] * sin_xyz[2] +
          point[2] * sin_xyz[0] * sin_xyz[2] +
          point[0] * cos_xyz[1] * cos_xyz[2],

          point[1] * cos_xyz[0] * cos_xyz[2] +
          point[2] * sin_xyz[0] * cos_xyz[2] -
          point[1] * sin_xyz[0] * sin_xyz[1] * sin_xyz[2] +
          point[2] * cos_xyz[0] * sin_xyz[1] * sin_xyz[2] -
          point[0] * cos_xyz[1] * sin_xyz[2],

          point[2] * cos_xyz[0] * cos_xyz[1] -
          point[1] * sin_xyz[0] * cos_xyz[1] +
          point[0] * sin_xyz[1]
    ])
}
