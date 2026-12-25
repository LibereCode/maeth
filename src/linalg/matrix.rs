//! # NOTE:
//! - preferred matrix implementation.

use std::{iter::Sum, ops::Mul};

#[derive(Debug, Clone, PartialEq)]
pub struct Mat<T, const ROWS: usize, const COLS: usize> {
    pub data: [[T; COLS]; ROWS],
}

#[derive(Debug, Clone, PartialEq)]
pub struct VecN<T, const N: usize> {
    pub data: [T; N],
}

impl<T, const ROWS: usize, const COLS: usize> Mat<T, ROWS, COLS> {
    pub const fn new(data: [[T; COLS]; ROWS]) -> Self {
        Self { data }
    }
}

macro_rules! mat {
    ($rows:expr, $cols:expr, [$($value:expr),* $(,)?]) => {{
        const ROWS: usize = $rows;
        const COLS: usize = $cols;
        const ELEMENTS: usize = [$(stringify!($value)),*].len();

        const _: [(); ROWS * COLS] = [(); ELEMENTS];

        let mut values = [$($value),*].into_iter();
        let data = std::array::from_fn(|_| {
            std::array::from_fn(|_| values.next().expect("Matrix's item-count should match ROWS*COLS"))
        });

        Mat::<_, ROWS, COLS>::new(data)
    }};
}

impl<T, const N: usize> VecN<T, N> {
    pub fn new(data: [T; N]) -> Self {
        Self { data }
    }
}

// // VecN as a column matrix: N × 1
// impl<const N: usize> From<VecN<N>> for Mat<f32, N, 1> {
//     fn from(v: VecN<N>) -> Self {
//         Self {
//             data: v.data.map(|x| [x]),
//         }
//     }
// }
// // VecN as a row matrix: 1 × N
// impl<const N: usize> From<VecN<N>> for Mat<f32, 1, N> {
//     fn from(v: VecN<N>) -> Self {
//         Self { data: [v.data] }
//     }
// }

// Multiply an R × C matrix by a length-C vector, producing a length-R vector.
impl<T, const R: usize, const C: usize> Mat<T, R, C>
where
    T: Mul<T, Output = T> + Sum + Copy,
{
    pub fn mul_vec(&self, v: &VecN<T, C>) -> VecN<T, R> {
        VecN::new(std::array::from_fn(|r| {
            (0..C).map(|c| self.data[r][c] * v.data[c]).sum()
        }))
    }
}

/// # Panics
/// Will panic if `assert_eq!` fails.
#[allow(clippy::float_cmp)]
pub fn run() {
    let m = mat![2, 3, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]];

    let v = VecN::new([10.0, 20.0, 30.0]);
    let result = m.mul_vec(&v);

    assert_eq!(result.data, [140.0, 320.0]);

    // let column: Mat<f32, 3, 1> = v.clone().into();
    // let row: Mat<f32, 1, 3> = v.into();
    let column = mat![3, 1, [10.0, 20.0, 30.0]];
    let row = mat![1, 3, [10.0, 20.0, 30.0]];

    println!("{m:?}");
    println!("{column:?}");
    println!("{row:?}");
}
