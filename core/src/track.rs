//! A closed track: two wall polylines offset from a centerline, and one
//! checkpoint gate per centerline point.

use crate::math::{Segment, Vec2};

/// Axis-aligned bounding box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: Vec2,
    pub max: Vec2,
}

impl Bounds {
    #[must_use]
    pub fn of(points: impl IntoIterator<Item = Vec2>) -> Self {
        let mut points = points.into_iter();
        let first = points.next().unwrap_or(Vec2::ZERO);
        points.fold(Self { min: first, max: first }, |b, p| Self { min: b.min.min(p), max: b.max.max(p) })
    }

    #[must_use]
    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    #[must_use]
    pub fn center(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }
}

/// A wall segment with its bounding circle, so sensor rays and collision
/// checks can skip walls that are out of reach without touching them.
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub segment: Segment,
    pub center: Vec2,
    pub radius: f32,
}

impl Wall {
    fn new(segment: Segment) -> Self {
        Self { segment, center: segment.midpoint(), radius: segment.length() * 0.5 }
    }

    /// True if some point of the wall may lie within `range` of `p`.
    #[must_use]
    pub fn within(&self, p: Vec2, range: f32) -> bool {
        self.center.distance(p) <= range + self.radius
    }
}

#[derive(Clone, Debug)]
pub struct Track {
    pub inner: Vec<Vec2>,
    pub outer: Vec<Vec2>,
    pub walls: Vec<Wall>,
    /// Checkpoints in driving order; gate 0 is the start / finish line.
    pub gates: Vec<Segment>,
    pub start: Vec2,
    pub start_dir: Vec2,
    pub bounds: Bounds,
}

impl Track {
    /// Builds the walls `half` units to either side of a closed centerline.
    ///
    /// # Panics
    /// If the centerline has fewer than three points.
    #[must_use]
    pub fn from_centerline(center: &[Vec2], half: f32) -> Track {
        let n = center.len();
        assert!(n >= 3, "a centerline needs at least three points");
        let (inner, outer): (Vec<Vec2>, Vec<Vec2>) = (0..n)
            .map(|i| {
                let prev = center[(i + n - 1) % n];
                let next = center[(i + 1) % n];
                let normal = (next - prev).normalized().perp();
                (center[i] - normal * half, center[i] + normal * half)
            })
            .unzip();

        let walls = (0..n)
            .flat_map(|i| {
                let j = (i + 1) % n;
                [Wall::new(Segment::new(inner[i], inner[j])), Wall::new(Segment::new(outer[i], outer[j]))]
            })
            .collect();
        let gates = inner.iter().zip(&outer).map(|(&a, &b)| Segment::new(a, b)).collect();
        let bounds = Bounds::of(inner.iter().chain(&outer).copied());

        Track { start: center[0], start_dir: (center[1] - center[0]).normalized(), inner, outer, walls, gates, bounds }
    }

    /// A smooth closed loop from a sum of harmonics: deterministic and with
    /// a few interesting corners.
    #[must_use]
    pub fn default_loop() -> Track {
        const POINTS: usize = 48;
        let center: Vec<Vec2> = (0..POINTS)
            .map(|i| {
                let t = std::f32::consts::TAU * i as f32 / POINTS as f32;
                let r = 260.0 + 70.0 * (3.0 * t).sin() + 40.0 * (2.0 * t).cos();
                Vec2::new(560.0 + r * t.cos(), 420.0 + r * t.sin())
            })
            .collect();
        Track::from_centerline(&center, 46.0)
    }
}
