use std::ops::{Add, Sub, Mul};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn dot(self, o: Vec2) -> f32 { self.x * o.x + self.y * o.y }
    pub fn len_sq(self) -> f32 { self.dot(self) }
    pub fn len(self) -> f32 { self.len_sq().sqrt() }
    pub fn normalized(self) -> Vec2 {
        let l = self.len();
        if l > 1e-9 { self * (1.0 / l) } else { self }
    }
    pub fn perp(self) -> Vec2 { Vec2::new(-self.y, self.x) }
    pub fn rotate(self, a: f32) -> Vec2 {
        let (s, c) = a.sin_cos();
        Vec2::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }
    pub fn from_angle(a: f32) -> Vec2 {
        let (s, c) = a.sin_cos();
        Vec2::new(c, s)
    }
    pub fn angle(self) -> f32 { self.y.atan2(self.x) }
    pub fn dist(self, o: Vec2) -> f32 { (self - o).len() }
}

impl Add for Vec2 { type Output = Vec2; fn add(self, o: Vec2) -> Vec2 { Vec2::new(self.x + o.x, self.y + o.y) } }
impl Sub for Vec2 { type Output = Vec2; fn sub(self, o: Vec2) -> Vec2 { Vec2::new(self.x - o.x, self.y - o.y) } }
impl Mul<f32> for Vec2 { type Output = Vec2; fn mul(self, s: f32) -> Vec2 { Vec2::new(self.x * s, self.y * s) } }

// xorshift64* — детерминированный PRNG без зависимостей
pub struct Rng { s: u64 }

impl Rng {
    pub fn new(seed: u64) -> Self { Self { s: (seed ^ 0x9E37_79B9_7F4A_7C15) | 1 } }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.s;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.s = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn unit(&mut self) -> f32 { (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.unit() }
    pub fn below(&mut self, n: usize) -> usize { (self.next_u64() % n as u64) as usize }

    pub fn gaussian(&mut self) -> f32 {
        let u1 = self.unit().max(1e-7);
        let u2 = self.unit();
        (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos()
    }
}

// Луч origin+t*dir (dir единичный, t>=0) против отрезка a-b. Возвращает дистанцию до пересечения.
pub fn ray_segment(origin: Vec2, dir: Vec2, a: Vec2, b: Vec2) -> Option<f32> {
    let v1 = origin - a;
    let v2 = b - a;
    let v3 = Vec2::new(-dir.y, dir.x);
    let denom = v2.dot(v3);
    if denom.abs() < 1e-9 { return None; }
    let t1 = (v2.x * v1.y - v2.y * v1.x) / denom;
    let t2 = v1.dot(v3) / denom;
    if t1 >= 0.0 && (0.0..=1.0).contains(&t2) { Some(t1) } else { None }
}

// Пересекаются ли отрезки p1-p2 и p3-p4.
pub fn seg_seg(p1: Vec2, p2: Vec2, p3: Vec2, p4: Vec2) -> bool {
    fn ccw(a: Vec2, b: Vec2, c: Vec2) -> f32 {
        (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
    }
    let d1 = ccw(p3, p4, p1);
    let d2 = ccw(p3, p4, p2);
    let d3 = ccw(p1, p2, p3);
    let d4 = ccw(p1, p2, p4);
    ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0))
}

// Расстояние от точки p до отрезка a-b.
pub fn point_seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.len_sq().max(1e-9)).clamp(0.0, 1.0);
    p.dist(a + ab * t)
}
