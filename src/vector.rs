use std::ops::{Add, Mul, Neg, Sub};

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
