//! 2D vectors, a deterministic PRNG and the segment geometry the sensors and
//! collisions are built on.

use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2::new(0.0, 0.0);

    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Unit vector pointing along angle `a` (radians).
    #[must_use]
    pub fn from_angle(a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self::new(c, s)
    }

    #[must_use]
    pub fn dot(self, o: Vec2) -> f32 {
        self.x * o.x + self.y * o.y
    }

    #[must_use]
    pub fn length_sq(self) -> f32 {
        self.dot(self)
    }

    #[must_use]
    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    /// The vector scaled to unit length; a (near) zero vector stays as it is.
    #[must_use]
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-9 { self * (1.0 / l) } else { self }
    }

    /// Rotated 90 degrees counter-clockwise.
    #[must_use]
    pub const fn perp(self) -> Self {
        Self::new(-self.y, self.x)
    }

    #[must_use]
    pub fn rotated(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }

    #[must_use]
    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }

    #[must_use]
    pub fn distance(self, o: Vec2) -> f32 {
        (self - o).length()
    }

    #[must_use]
    pub fn min(self, o: Vec2) -> Self {
        Self::new(self.x.min(o.x), self.y.min(o.y))
    }

    #[must_use]
    pub fn max(self, o: Vec2) -> Self {
        Self::new(self.x.max(o.x), self.y.max(o.y))
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, s: f32) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }
}

impl Mul<Vec2> for f32 {
    type Output = Vec2;
    fn mul(self, v: Vec2) -> Vec2 {
        v * self
    }
}

impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Vec2) {
        *self = *self + o;
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, o: Vec2) {
        *self = *self - o;
    }
}

/// A line segment between two points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub a: Vec2,
    pub b: Vec2,
}

impl Segment {
    #[must_use]
    pub const fn new(a: Vec2, b: Vec2) -> Self {
        Self { a, b }
    }

    #[must_use]
    pub fn midpoint(self) -> Vec2 {
        (self.a + self.b) * 0.5
    }

    #[must_use]
    pub fn length(self) -> f32 {
        self.a.distance(self.b)
    }

    /// Distance from the ray `origin + t * dir` (`dir` unit length, `t >= 0`)
    /// to where it enters this segment, if it does.
    #[must_use]
    pub fn ray_hit(self, origin: Vec2, dir: Vec2) -> Option<f32> {
        let v1 = origin - self.a;
        let v2 = self.b - self.a;
        let v3 = dir.perp();
        let denom = v2.dot(v3);
        if denom.abs() < 1e-9 {
            return None;
        }
        let t1 = (v2.x * v1.y - v2.y * v1.x) / denom;
        let t2 = v1.dot(v3) / denom;
        (t1 >= 0.0 && (0.0..=1.0).contains(&t2)).then_some(t1)
    }

    /// Whether the two segments properly cross each other.
    #[must_use]
    pub fn crosses(self, o: Segment) -> bool {
        fn side(a: Vec2, b: Vec2, c: Vec2) -> bool {
            (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x) > 0.0
        }
        side(o.a, o.b, self.a) != side(o.a, o.b, self.b) && side(self.a, self.b, o.a) != side(self.a, self.b, o.b)
    }

    /// Distance from point `p` to the nearest point of the segment.
    #[must_use]
    pub fn distance_to(self, p: Vec2) -> f32 {
        let ab = self.b - self.a;
        let t = ((p - self.a).dot(ab) / ab.length_sq().max(1e-9)).clamp(0.0, 1.0);
        p.distance(self.a + ab * t)
    }
}

/// xorshift64*: a small deterministic generator, so a seed reproduces a run.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: (seed ^ 0x9E37_79B9_7F4A_7C15) | 1 }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in `[0, 1)` with 24 bits of resolution.
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform in `[a, b)`.
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }

    /// Uniform index in `0..n`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    /// Standard normal deviate (Box-Muller).
    pub fn gaussian(&mut self) -> f32 {
        let u1 = self.unit().max(1e-7);
        let u2 = self.unit();
        (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos()
    }
}
