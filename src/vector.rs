use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

// ========== Fixed Sized Vectors ==========

#[derive(Debug, Clone, Copy)]
/// Simple f32 2D vector
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    /// $ vector(a,b) $
    /// # Example
    /// ```rust
    /// use maeth::vector::Vec2;
    /// let (a, b) = (3.0, 4.0);
    /// let v = Vec2 { x: a, y: b };
    /// assert_eq!((v.x, v.y), (a, b));
    /// ```
    #[must_use]
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    /// $ |vector(a,b)|  = (a²+b²)^½ $
    /// # Example
    /// ```rust
    /// use maeth::vector::Vec2;
    /// let (x, y) = (3.0f32, 4.0f32);
    /// let v = Vec2 { x, y };
    /// assert_eq!(v.abs(), (x.powi(2)+y.powi(2)).sqrt() );
    /// ```
    #[must_use]
    pub fn abs(self) -> f32 {
        self.x.hypot(self.y) // == ((self.0).powi(2) + (self.1).powi(2)).sqrt()
    }
    /// Rotate self counterclockwise by a number of degrees
    /// Imagine self as the x-axis and perpendicular vector as the y-axis, and it become easy.
    /// $$
    /// x, y = vector(a,b), vector(-b,a)
    /// c, s = cos(rad), sin(rad)
    /// v = x*c + y*s = vector(ac-bs, bc+as)
    /// $$
    /// # Example
    /// ```rust
    /// use maeth::vector::Vec2;
    /// let (x, y) = (3.0, 4.0);
    /// let v = Vec2 { x, y }.rotate(90.0);
    /// assert_eq!((v.x.round(), v.y.round()), (-y, x));
    /// ```
    #[must_use]
    pub fn rotate(self, angle: f32) -> Self {
        let perp = Vec2 {
            x: -self.y,
            y: self.x,
        };
        let rad = angle.to_radians();
        let (c, s) = (rad.cos(), rad.sin());
        self * c + perp * s
    }
}
impl Add for Vec2 {
    type Output = Self;
    /// $ vector(a,b) + vector(c,d) = vector(a+c,b+d) $
    /// # Example
    /// ```rust
    /// use maeth::vector::Vec2;
    /// let (a, b, c, d) = (3.0, 4.0, 5.0, 12.0);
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
impl Sub for Vec2 {
    /// $ vector(a,b) - vector(c,d) = vector(a-c,b-d) $
    type Output = Self;
    /// # Example
    /// ```rust
    /// use maeth::vector::Vec2;
    /// let (a, b, c, d) = (3.0, 4.0, 5.0, 12.0);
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
impl Mul for Vec2 {
    type Output = Self;
    /// **Vector multiplication**
    /// $ vector(a,b) * vector(c,d) = vector(ac,bd) $
    /// # Example
    /// ```rust
    /// use maeth::vector::Vec2;
    /// let (a, b, c, d) = (3.0, 4.0, 5.0, 12.0);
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
impl Mul<f32> for Vec2 {
    type Output = Self;
    /// **Skalar multiplication**
    /// $ vector(a,b) * c = vector(ac,bc) $
    /// # Example
    /// ```rust
    /// use maeth::vector::Vec2;
    /// let (x, y, s) = (1.0, 2.0, 3.0);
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
impl Neg for Vec2 {
    type Output = Self;
    /// $ -vector(a,b)  = vector(-a,-b) $
    /// # Example
    /// ```rust
    /// use maeth::vector::Vec2;
    /// let (x, y) = (3.0, 4.0);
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

// ========== Dynamic Sized Vectors ==========

#[derive(Debug, Clone, PartialEq)]
pub struct Vector(pub Vec<f32>);

impl Vector {
    #[must_use]
    pub fn new(v: Vec<f32>) -> Self {
        Self(v)
    }

    /// # Errors
    /// Will return error if either `Vector` is empty and/or they are not the same length.
    pub fn zip_items(self, rhs: Self, op: fn(a: f32, b: f32) -> f32) -> Result<Self, String> {
        // ensure lhs and rhs are the same length and not empty.
        if self.0.is_empty() {
            return Err("`lhs` was empty, not allowed".to_string());
        } else if rhs.0.is_empty() {
            return Err("`rhs` was empty, not allowed".to_string());
        } else if self.0.len() != rhs.0.len() {
            return Err(format!(
                "Vectors where not equal length. lhs: {self:?}, rhs: {rhs:?}"
            ));
        }
        // Zip together the pairs by using the `op` _operator_
        Ok(Vector(
            self.0
                .into_iter()
                .zip(rhs.0)
                .map(|(a, b)| op(a, b))
                .collect(),
        ))
    }
    /// # Errors
    /// Will return error if either `Vector` is empty and/or they are not the same length.
    pub fn zip_assign(
        &mut self,
        rhs: &Self,
        mut op: impl FnMut(&mut f32, f32),
    ) -> Result<(), String> {
        // ensure lhs and rhs are the same length and not empty.
        if self.0.is_empty() {
            return Err("`lhs` was empty, not allowed".to_string());
        } else if rhs.0.is_empty() {
            return Err("`rhs` was empty, not allowed".to_string());
        } else if self.0.len() != rhs.0.len() {
            return Err(format!(
                "Vectors where not equal length. lhs: {self:?}, rhs: {rhs:?}"
            ));
        }
        // Zip together the pairs by using the `op` _operator_
        for (a, &b) in self.0.iter_mut().zip(&rhs.0) {
            op(a, b);
        }
        Ok(())
    }
    /// Get a _perpendicular_ vector (I think this counts).
    /// # Example
    /// ```rust
    /// use maeth::vector::Vector;
    /// let (a,b,c,d) = (1.0, 3.0, 3.0, 7.0);
    /// let va = Vector(vec![a,b,c,d]);
    /// assert_eq!(&va.get_perp().0, &[-3.0, 1.0, 0.0, 0.0]);
    /// ```
    #[must_use]
    pub fn get_perp(&self) -> Self {
        let mut perp = vec![0f32; self.0.len()];
        (perp[0], perp[1]) = (-self.0[1], self.0[0]);
        Self(perp)
    }
}
impl From<Vec<f32>> for Vector {
    fn from(value: Vec<f32>) -> Self {
        Vector(value)
    }
}

impl Add for Vector {
    type Output = Self;
    /// # Example
    /// ```rust
    /// use maeth::vector::Vector;
    /// let (a,b, c,d) = (3.0, 4.0, 6.0, 8.0);
    /// let v = Vector(vec![a,b]) + Vector(vec![c,d]);
    /// assert_eq!(&v.0, &[a+c,b+d]);
    /// ```
    fn add(self, rhs: Self) -> Self::Output {
        self.zip_items(rhs, |a: f32, b: f32| a + b).unwrap()
    }
}
impl AddAssign for Vector {
    /// # Example
    /// ```rust
    /// use maeth::vector::Vector;
    /// let (a,b,c,d) = (3.0,4.0, 6.0,8.0);
    /// let mut v = Vector(vec![a,b]);
    ///         v += Vector(vec![c,d]);
    /// assert_eq!(&v.0, &[a+c,b+d]);
    /// ```
    fn add_assign(&mut self, rhs: Self) {
        let _ = self.zip_assign(&rhs, |a, b| *a += b);
    }
}
impl Sub for Vector {
    type Output = Self;
    /// # Example
    /// ```rust
    /// use maeth::vector::Vector;
    /// let (a,b, c,d) = (3.0, 4.0, 6.0, 8.0);
    /// let v = Vector(vec![a,b]) - Vector(vec![c,d]);
    /// assert_eq!(&v.0, &[a-c,b-d]);
    /// ```
    fn sub(self, rhs: Self) -> Self::Output {
        self.zip_items(rhs, |a: f32, b: f32| a - b).unwrap()
    }
}
impl SubAssign for Vector {
    /// # Example
    /// ```rust
    /// use maeth::vector::Vector;
    /// let (a,b,c,d) = (3.0,4.0, 6.0,8.0);
    /// let mut v = Vector(vec![a,b]);
    ///         v -= Vector(vec![c,d]);
    /// assert_eq!(&v.0, &[a-c,b-d]);
    /// ```
    fn sub_assign(&mut self, rhs: Self) {
        let _ = self.zip_assign(&rhs, |a, b| *a -= b);
    }
}
impl Mul for Vector {
    type Output = Self;
    /// **Vector**-_Vector_ multiplication.
    /// # Example
    /// ```rust
    /// use maeth::vector::Vector;
    /// let (a,b, c,d) = (3.0, 4.0, 6.0, 8.0);
    /// let v = Vector(vec![a,b]) * Vector(vec![c,d]);
    /// assert_eq!(&v.0, &[a*c,b*d]);
    /// ```
    fn mul(self, rhs: Self) -> Self::Output {
        self.zip_items(rhs, |a: f32, b: f32| a * b).unwrap()
    }
}
impl Mul<f32> for Vector {
    type Output = Self;
    /// **Skalar** _Vector_ multiplication.
    /// # Example
    /// ```rust
    /// use maeth::vector::Vector;
    /// let (a,b,c) = (3.0, 4.0, 5.0);
    /// let v = Vector(vec![a,b]) * c;
    /// assert_eq!(&v.0, &[a*c,b*c]);
    /// ```
    fn mul(self, skalar: f32) -> Self::Output {
        Vector(self.0.iter().map(|n| n * skalar).collect())
    }
}
impl MulAssign for Vector {
    /// # Example
    /// ```rust
    /// use maeth::vector::Vector;
    /// let (a,b,c,d) = (3.0,4.0, 6.0,8.0);
    /// let mut v = Vector(vec![a,b]);
    ///         v *= Vector(vec![c,d]);
    /// assert_eq!(&v.0, &[a*c,b*d]);
    /// ```
    fn mul_assign(&mut self, rhs: Self) {
        let _ = self.zip_assign(&rhs, |a, b| *a *= b);
    }
}
impl Neg for Vector {
    type Output = Self;
    /// # Example
    /// ```rust
    /// use maeth::vector::Vector;
    /// let (a, b, c) = (3.0, 4.0, 6.0);
    /// let v = -Vector(vec![a,b,c]);
    /// assert_eq!(&v.0, &[-a,-b,-c]);
    /// ```
    fn neg(self) -> Self::Output {
        Vector(self.0.iter().map(|a| -a).collect())
    }
}
