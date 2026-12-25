use std::{
    array,
    fmt::Debug,
    ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

// ========== N Sized Vectors ==========

/// A custom `Vec`/_Arr_ with a fixed length and mutable items.
/// Had to create it as a struct, because you can't
/// impl native _Traits_ (like `std::ops::Add`) for native types.
///
/// Under the hood it is just a _tuple-struct_, holding just a single _array_.
#[derive(Debug, Clone, Copy)]
pub struct VecN<T, const L: usize>(pub [T; L]);

impl<T, const L: usize> VecN<T, L>
where
    T: Debug + Copy + Neg<Output = T> + From<f32>,
{
    #[must_use]
    pub fn new(a: [T; L]) -> Self {
        Self(a)
    }

    /// # Errors
    /// Will return error if either `VecN` is empty and/or they are not the same length.
    ///
    /// # Panics
    /// Will panic if you by some magic, manage to try and zip 2 `VecN` of different lengths.
    pub fn zip_items(self, rhs: &Self, op: fn(a: T, b: T) -> T) -> Result<Self, String> {
        // ensure lhs and rhs are the same length and not empty.
        if self.0.is_empty() {
            return Err("`lhs` was empty, not allowed".to_string());
        } else if rhs.0.is_empty() {
            return Err("`rhs` was empty, not allowed".to_string());
        } else if self.0.len() != rhs.0.len() {
            return Err(format!(
                "VecN where not equal length. lhs: {self:?}, rhs: {rhs:?}"
            ));
        }
        // Zip together the pairs by using the `op` _operator_
        let mut iter = self.0.into_iter().zip(rhs.0).map(|(a, b)| op(a, b));
        Ok(VecN(array::from_fn(|_| {
            iter.next().expect("VecN array len (should) always match.")
        })))
    }
    /// # Errors
    /// Will return error if either `VecN` is empty and/or they are not the same length.
    pub fn zip_assign(&mut self, rhs: &Self, mut op: impl FnMut(&mut T, T)) -> Result<(), String> {
        // ensure lhs and rhs are the same length and not empty.
        if self.0.is_empty() {
            return Err("`lhs` was empty, not allowed".to_string());
        } else if rhs.0.is_empty() {
            return Err("`rhs` was empty, not allowed".to_string());
        }
        // Zip together the pairs by using the `op` _operator_
        for (a, &b) in self.0.iter_mut().zip(&rhs.0) {
            op(a, b);
        }
        Ok(())
    }
    /// Get a _perpendicular_ vector (I think this counts).
    /// Will return `None` if `VecN` has fewer than $2$ elements.
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::VecN;
    /// let (a,b,c,d) = (1.0f32, 3.0f32, 3.0f32, 7.0f32);
    /// let va: VecN<f32, 4> = VecN([a,b,c,d]);
    /// let perp = va.get_perp().unwrap();
    /// assert_eq!(&perp.0, &[-3.0, 1.0, 0.0, 0.0]);
    /// ```
    #[must_use]
    pub fn get_perp(&self) -> Option<Self> {
        let len = self.0.len();
        if len < 2 {
            return None;
        }
        let mut perp = [T::from(0f32); L];
        (perp[0], perp[1]) = (-self.0[1], self.0[0]);
        Some(Self(perp))
    }
}

impl<T, const L: usize> From<[T; L]> for VecN<T, L> {
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::VecN;
    /// ```
    fn from(value: [T; L]) -> Self {
        VecN(value)
    }
}

/// `VecN` addition (`+`)
///
/// # Example
/// ```rust
/// use maeth::linalg::vector::{self,VecN};
/// let (a,b, c,d) = (3.0, 4.0, 6.0, 8.0);
/// let v: VecN<f32, 2> = vector::plus(&VecN([a,b]), &VecN([c,d]));
/// assert_eq!(&v.0, &[a+c,b+d]);
/// ```
pub fn plus<T, const L: usize>(lhs: &VecN<T, L>, rhs: &VecN<T, L>) -> VecN<T, L>
where
    T: Debug + Copy + Neg<Output = T> + Add<T, Output = T> + From<f32>,
{
    VecN(array::from_fn(|i| lhs.0[i] + rhs.0[i]))
}
impl<T, const L: usize> Add for VecN<T, L>
where
    T: Debug + Copy + Neg<Output = T> + Add<T, Output = T> + From<f32>,
{
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        plus(&self, &rhs)
    }
}

/// `VecN` increment (`+=`).
///
/// Can also use `lhs += rhs`.
///
/// # Example
/// ```rust
/// use maeth::linalg::vector::{self,VecN};
/// let (a,b,c,d) = (3.0,4.0, 6.0,8.0);
/// let mut v: VecN<f32, 2> = VecN([a,b]);
/// vector::increment_by(&mut v, &VecN([c,d]));
/// assert_eq!(&v.0, &[a+c,b+d]);
/// ```
pub fn increment_by<T, const L: usize>(lhs: &mut VecN<T, L>, rhs: &VecN<T, L>)
where
    T: Debug + Copy + Neg<Output = T> + AddAssign<T> + From<f32>,
{
    let _ = lhs.zip_assign(rhs, |a, b| *a += b);
}
impl<T, const L: usize> AddAssign for VecN<T, L>
where
    T: Debug + Copy + Neg<Output = T> + AddAssign<T> + From<f32>,
{
    fn add_assign(&mut self, rhs: Self) {
        increment_by(self, &rhs);
    }
}

/// `VecN` subtraction (`-`)
///
/// Can also use `lhs - rhs`.
///
/// # Example
/// ```rust
/// use maeth::linalg::vector::{self, VecN};
/// let (a,b, c,d) = (3.0, 4.0, 6.0, 8.0);
/// let v: VecN<f32, 2> = vector::minus(&VecN([a,b]), &VecN([c,d]));
/// assert_eq!(&v.0, &[a-c,b-d]);
/// ```
pub fn minus<T, const L: usize>(lhs: &VecN<T, L>, rhs: &VecN<T, L>) -> VecN<T, L>
where
    T: Debug + Copy + Neg<Output = T> + Sub<T, Output = T> + From<f32>,
{
    VecN(array::from_fn(|i| lhs.0[i] - rhs.0[i]))
}
impl<T, const L: usize> Sub for VecN<T, L>
where
    T: Debug + Copy + Neg<Output = T> + Sub<T, Output = T> + From<f32>,
{
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        minus(&self, &rhs)
    }
}

/// `VecN` decrement (`-=`)
///
/// Can also use `lhs -= rhs`.
///
/// # Example
/// ```rust
/// use maeth::linalg::vector::{self, VecN};
/// let (a,b,c,d) = (3.0,4.0, 6.0,8.0);
/// let mut v: VecN<f32, 2> = VecN([a,b]);
/// vector::decrement_by(&mut v, &VecN([c,d]));
/// assert_eq!(&v.0, &[a-c,b-d]);
/// ```
pub fn decrement_by<T, const L: usize>(lhs: &mut VecN<T, L>, rhs: &VecN<T, L>)
where
    T: Debug + Copy + Neg<Output = T> + SubAssign<T> + From<f32>,
{
    let _ = lhs.zip_assign(rhs, |a, b| *a -= b);
}
impl<T, const L: usize> SubAssign for VecN<T, L>
where
    T: Debug + Copy + Neg<Output = T> + SubAssign<T> + From<f32>,
{
    fn sub_assign(&mut self, rhs: Self) {
        decrement_by(self, &rhs);
    }
}

/// `VecN` multiplication (`*`)
///
/// Can also use `lhs * rhs`.
///
/// # Example
/// ```rust
/// use maeth::linalg::vector::{self, VecN};
/// let (a,b, c,d) = (3.0, 4.0, 6.0, 8.0);
/// let v: VecN<f32, 2> = vector::multiply(&VecN([a,b]), &VecN([c,d]));
/// assert_eq!(&v.0, &[a*c,b*d]);
/// ```
pub fn multiply<T, const L: usize>(lhs: &VecN<T, L>, rhs: &VecN<T, L>) -> VecN<T, L>
where
    T: Debug + From<f32> + Copy + Neg<Output = T> + Mul<T, Output = T>,
{
    VecN(array::from_fn(|i| lhs.0[i] * rhs.0[i]))
}
impl<T, const L: usize> Mul for VecN<T, L>
where
    T: Debug + From<f32> + Copy + Neg<Output = T> + Mul<T, Output = T>,
{
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        multiply(&self, &rhs)
    }
}

/// `VecN` **scalar** multiplication (`*`)
///
/// Can also use `lhs * scalar`.
///
/// # Example
/// ```rust
/// use maeth::linalg::vector::{self, VecN};
/// let (a,b,c) = (3_f64, 4_f64, 5_f64);
/// let v: VecN<f64, 2> = vector::scalar_mul(&VecN([a,b]), c);
/// assert_eq!(&v.0, &[a*c, b*c]);
/// ```
pub fn scalar_mul<T, const L: usize>(lhs: &VecN<T, L>, scalar: T) -> VecN<T, L>
where
    T: Mul<T, Output = T> + Debug + Copy,
{
    VecN(array::from_fn(|i| lhs.0[i] * scalar))
}
macro_rules! impl_vec_scalar_mul {
    ($($t:ty),* $(,)?) => {
        $(
            impl<const L: usize> Mul<$t> for VecN<$t, L> {
                type Output = Self;
                fn mul(self, scalar: $t) -> Self::Output {
                    scalar_mul(&self, scalar)
                }
            }
        )*
    };
}
impl_vec_scalar_mul!(f32, f64, i32, i64, u32);

/// `VecN` scaling (`*=`)
///
/// Can also use `lhs *= rhs`.
///
/// # Example
/// ```rust
/// use maeth::linalg::vector::{self, VecN};
/// let (a,b,c,d) = (3.0,4.0, 6.0,8.0);
/// let mut v = VecN([a,b]);
/// vector::scale_by(&mut v, &VecN([c,d]));
/// assert_eq!(&v.0, &[a*c,b*d]);
/// ```
pub fn scale_by<T, const L: usize>(lhs: &mut VecN<T, L>, rhs: &VecN<T, L>)
where
    T: Debug + From<f32> + Copy + Neg<Output = T> + MulAssign<T>,
{
    let _ = lhs.zip_assign(rhs, |a, b| *a *= b);
}
impl<T, const L: usize> MulAssign for VecN<T, L>
where
    T: Debug + From<f32> + Copy + Neg<Output = T> + MulAssign<T>,
{
    fn mul_assign(&mut self, rhs: Self) {
        scale_by(self, &rhs);
    }
}
macro_rules! impl_scalar_mul_assign {
    ($($t:ty),* $(,)?) => {
        $(
            impl<const L: usize> MulAssign<$t> for VecN<$t, L> {
                fn mul_assign(&mut self, scalar: $t) {
                    for n in &mut self.0 {
                        *n *= scalar;
                    }
                }
            }
        )*
    };
}
impl_scalar_mul_assign!(f32, f64, i32, i64, u32);

impl<T, const L: usize> Neg for VecN<T, L>
where
    T: Debug + Default + Copy + Neg<Output = T>,
{
    type Output = Self;
    /// `VecN` _Unary_ `-` operation.
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::VecN;
    /// let (a, b, c) = (3.0, 4.0, 6.0);
    /// let v = -VecN([a,b,c]);
    /// assert_eq!(&v.0, &[-a,-b,-c]);
    /// ```
    fn neg(self) -> Self::Output {
        VecN(array::from_fn(|i| -self.0[i]))
    }
}
impl<T, const L: usize> PartialEq for VecN<T, L>
where
    T: PartialEq<T>,
{
    /// **Vector**-`VecN` `==` operation.
    ///
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::VecN;
    /// let (a,b,c) = (3.0, 4.0, 6.0);
    /// let v1 = VecN([a,b,c]);
    /// assert_eq!(v1, VecN([a,b,c]));
    /// ```
    fn eq(&self, other: &Self) -> bool {
        for (l, r) in self.0.iter().zip(other.0.iter()) {
            if l != r {
                return false;
            }
        }
        true
    }
}
pub trait VecNFloat<T> {
    /// $ |vector(a,b)|  = (a²+b²)^½ $
    /// `((self.0).powi(2) + (self.1).powi(2)).sqrt()`
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::{VecN, VecNFloat};
    /// let (x, y) = (3.0f32, 4.0f32);
    /// let v = VecN([x,y]);
    /// assert_eq!(v.abs(), (x.powi(2)+y.powi(2)).sqrt() );
    /// ```
    #[must_use]
    fn abs(&self) -> T;

    /// Rotate self counterclockwise by a number of degrees
    /// Imagine self as the x-axis and perpendicular vector as the y-axis, and it become easy.
    /// $$
    /// x, y = vector(a,b), vector(-b,a)
    /// c, s = cos(rad), sin(rad)
    /// v = x*c + y*s = vector(ac-bs, bc+as)
    /// $$
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::{VecN, VecNFloat};
    /// let (x, y) = (3.0f32, 4.0f32);
    /// let v = VecN([x,y]).rotate(90.0);
    /// assert_eq!((v.0[0].round(), v.0[1].round()), (-y, x));
    /// ```
    #[must_use]
    fn rotate(self, angle: T) -> Self;
}

macro_rules! impl_vec_n_float {
    ($($t:ty),* $(,)?) => {
        $(
            impl<const L: usize> VecNFloat<$t> for VecN<$t, L> {
                #[allow(clippy::cast_precision_loss)]
                fn abs(&self) -> $t {
                    let li = i32::try_from(L).expect("L should be smaller than i32::MAX");
                    let mut sum: $t = 0.0;
                    for i in self.0 {
                        sum += i.powi(li);
                    }
                    sum.powf(1.0 / L as $t)
                }
                fn rotate(self, angle: $t) -> Self {
                    assert!(self.0.len() >= 2, "Vector need >= 2 items to rotate.");
                    let perp = self.get_perp().expect("Get (a) perpetual VecN in rotate()");
                    let rad = angle.to_radians();
                    let (c, s) = (rad.cos(), rad.sin());
                    self * c + perp * s
                }

            }
            // impl `<`, `>`, `<=`, `>=`
            impl<const L: usize> PartialOrd for VecN<$t, L> {
                fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
                    let l_abs = self.abs();
                    let r_abs = rhs.abs();
                    l_abs.partial_cmp(&r_abs)
                }
            }
        )*
    };
}
impl_vec_n_float!(f32, f64);

// ========== Fixed Sized Vectors ==========

#[derive(Debug, Clone, Copy)]
/// Simple f32 2D vector
pub struct Vec2<T> {
    pub x: T,
    pub y: T,
}

impl<T> Vec2<T> {
    /// $ vector(a,b) $
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::Vec2;
    /// let (a, b) = (3.0, 4.0);
    /// let v = Vec2 { x: a, y: b };
    /// assert_eq!((v.x, v.y), (a, b));
    /// ```
    #[must_use]
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}
pub trait Vec2Float<T> {
    /// $ |vector(a,b)|  = (a²+b²)^½ $
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::{Vec2, Vec2Float};
    /// let (x, y) = (3.0f32, 4.0f32);
    /// let v = Vec2 { x, y };
    /// assert_eq!(v.abs(), (x.powi(2)+y.powi(2)).sqrt() );
    /// ```
    #[must_use]
    fn abs(self) -> T;

    /// Rotate self counterclockwise by a number of degrees
    /// Imagine self as the x-axis and perpendicular vector as the y-axis, and it become easy.
    /// $$
    /// x, y = vector(a,b), vector(-b,a)
    /// c, s = cos(rad), sin(rad)
    /// v = x*c + y*s = vector(ac-bs, bc+as)
    /// $$
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::{Vec2, Vec2Float};
    /// let (x, y) = (3.0f32, 4.0f32);
    /// let v = Vec2 { x, y }.rotate(90.0);
    /// assert_eq!((v.x.round(), v.y.round()), (-y, x));
    /// ```
    #[must_use]
    fn rotate(self, angle: T) -> Self;
}
impl Vec2Float<f32> for Vec2<f32> {
    fn abs(self) -> f32 {
        self.x.hypot(self.y) // == ((self.0).powi(2) + (self.1).powi(2)).sqrt()
    }
    fn rotate(self, angle: f32) -> Self {
        let perp = Vec2 {
            x: -self.y,
            y: self.x,
        };
        let rad = angle.to_radians();
        let (c, s) = (rad.cos(), rad.sin());
        self * c + perp * s
    }
}
impl Vec2Float<f64> for Vec2<f64> {
    fn abs(self) -> f64 {
        self.x.hypot(self.y) // == ((self.0).powi(2) + (self.1).powi(2)).sqrt()
    }
    fn rotate(self, angle: f64) -> Self {
        let perp = Vec2 {
            x: -self.y,
            y: self.x,
        };
        let rad = angle.to_radians();
        let (c, s) = (rad.cos(), rad.sin());
        self * c + perp * s
    }
}
impl<T: Add<T, Output = T>> Add for Vec2<T> {
    type Output = Self;
    /// $ vector(a,b) + vector(c,d) = vector(a+c,b+d) $
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::Vec2;
    /// let (a, b, c, d) = (3.0f32, 4.0f32, 5.0f32, 12.0f32);
    /// let v = Vec2 { x: a, y: b } + Vec2 { x: c, y: d };
    /// assert_eq!((v.x, v.y), (a+c, b+d));
    /// ```
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl<T: Sub<T, Output = T>> Sub for Vec2<T> {
    /// $ vector(a,b) - vector(c,d) = vector(a-c,b-d) $
    type Output = Self;
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::Vec2;
    /// let (a, b, c, d) = (3.0f32, 4.0f32, 5.0f32, 12.0f32);
    /// let v = Vec2 { x: a, y: b } - Vec2 { x: c, y: d };
    /// assert_eq!((v.x, v.y), (a-c, b-d));
    /// ```
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}
impl<T: Mul<T, Output = T>> Mul for Vec2<T> {
    type Output = Self;
    /// **Vector multiplication**
    /// $ vector(a,b) * vector(c,d) = vector(ac,bd) $
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::Vec2;
    /// let (a, b, c, d) = (3.0f32, 4.0f32, 5.0f32, 12.0f32);
    /// let v = Vec2 { x: a, y: b } * Vec2 { x: c, y: d };
    /// assert_eq!((v.x, v.y), (a*c, b*d));
    /// ```
    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}
impl Mul<f32> for Vec2<f32> {
    type Output = Self;
    /// **scalar multiplication**
    /// $ vector(a,b) * c = vector(ac,bc) $
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::Vec2;
    /// let (x, y, s) = (1.0f32, 2.0f32, 3.0f32);
    /// let v = Vec2 { x, y } * s;
    /// assert_eq!((v.x, v.y), (x*s, y*s));
    /// ```
    fn mul(self, rhs: f32) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}
impl Mul<f64> for Vec2<f64> {
    type Output = Self;
    /// **scalar multiplication**
    /// $ vector(a,b) * c = vector(ac,bc) $
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::Vec2;
    /// let (x, y, s) = (1.0f64, 2.0f64, 3.0f64);
    /// let v = Vec2 { x, y } * s;
    /// assert_eq!((v.x, v.y), (x*s, y*s));
    /// ```
    fn mul(self, rhs: f64) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}
impl<T: Neg<Output = T>> Neg for Vec2<T> {
    type Output = Self;
    /// $ -vector(a,b)  = vector(-a,-b) $
    /// # Example
    /// ```rust
    /// use maeth::linalg::vector::Vec2;
    /// let (x, y) = (3.0f32, 4.0f32);
    /// let v = - Vec2 { x, y };
    /// assert_eq!((v.x, v.y), (-x, -y));
    /// ```
    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}
