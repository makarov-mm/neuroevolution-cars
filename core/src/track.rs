use crate::math::Vec2;

pub struct Track {
    pub inner: Vec<Vec2>,
    pub outer: Vec<Vec2>,
    pub walls: Vec<(Vec2, Vec2)>,
    pub gates: Vec<(Vec2, Vec2)>,
    pub start: Vec2,
    pub start_dir: Vec2,
    pub min: Vec2,
    pub max: Vec2,
}

impl Track {
    pub fn from_centerline(center: &[Vec2], half: f32) -> Track {
        let n = center.len();
        let mut inner = Vec::with_capacity(n);
        let mut outer = Vec::with_capacity(n);
        for i in 0..n {
            let prev = center[(i + n - 1) % n];
            let next = center[(i + 1) % n];
            let nor = (next - prev).normalized().perp();
            inner.push(center[i] - nor * half);
            outer.push(center[i] + nor * half);
        }

        let mut walls = Vec::with_capacity(n * 2);
        for i in 0..n {
            walls.push((inner[i], inner[(i + 1) % n]));
            walls.push((outer[i], outer[(i + 1) % n]));
        }

        let gates: Vec<(Vec2, Vec2)> = (0..n).map(|i| (inner[i], outer[i])).collect();
        let start = center[0];
        let start_dir = (center[1] - center[0]).normalized();

        let mut min = center[0];
        let mut max = center[0];
        for p in inner.iter().chain(outer.iter()) {
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
        }

        Track { inner, outer, walls, gates, start, start_dir, min, max }
    }

    // Гладкий замкнутый трек из суммы гармоник — детерминированный и «интересный».
    pub fn default_loop() -> Track {
        let n = 48;
        let mut center = Vec::with_capacity(n);
        for i in 0..n {
            let t = std::f32::consts::TAU * i as f32 / n as f32;
            let r = 260.0 + 70.0 * (3.0 * t).sin() + 40.0 * (2.0 * t).cos();
            center.push(Vec2::new(560.0 + r * t.cos(), 420.0 + r * t.sin()));
        }
        Track::from_centerline(&center, 46.0)
    }
}
