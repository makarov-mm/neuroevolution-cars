use crate::math::{point_seg_dist, ray_segment, seg_seg, Vec2};
use crate::nn::Network;
use crate::track::Track;

pub const SENSOR_ANGLES: [f32; 5] = [-1.22, -0.6, 0.0, 0.6, 1.22];
pub const SENSOR_RANGE: f32 = 220.0;

pub const MAX_SPEED: f32 = 240.0;
pub const ACCEL: f32 = 320.0;
pub const DRAG: f32 = 0.992;
pub const TURN: f32 = 3.0;
pub const CAR_RADIUS: f32 = 7.0;
pub const MAX_TIME: f32 = 22.0;

pub struct Car {
    pub net: Network,
    pub pos: Vec2,
    pub angle: f32,
    pub speed: f32,
    pub alive: bool,
    pub fitness: f32,
    pub gate: usize,
    pub laps: u32,
    pub sensors: [f32; 5],
    pub time: f32,
    idle: f32,
    dist: f32,
}

impl Car {
    pub fn new(net: Network, start: Vec2, dir: Vec2) -> Self {
        Car {
            net,
            pos: start,
            angle: dir.angle(),
            speed: 0.0,
            alive: true,
            fitness: 0.0,
            gate: 1,
            laps: 0,
            sensors: [1.0; 5],
            time: 0.0,
            idle: 0.0,
            dist: 0.0,
        }
    }

    pub fn sense(&mut self, track: &Track) {
        let fwd = Vec2::from_angle(self.angle);
        for (k, off) in SENSOR_ANGLES.iter().enumerate() {
            let dir = fwd.rotate(*off);
            let mut best = SENSOR_RANGE;
            for (a, b) in track.walls.iter() {
                if let Some(t) = ray_segment(self.pos, dir, *a, *b) {
                    if t < best { best = t; }
                }
            }
            self.sensors[k] = best / SENSOR_RANGE;
        }
    }

    pub fn update(&mut self, track: &Track, dt: f32) {
        if !self.alive { return; }
        self.sense(track);

        let mut input = [0.0f32; 6];
        input[..5].copy_from_slice(&self.sensors);
        input[5] = self.speed / MAX_SPEED;

        let out = self.net.forward(&input);
        let steer = out[0];
        let throttle = out[1];

        self.speed = (self.speed + throttle * ACCEL * dt) * DRAG;
        self.speed = self.speed.clamp(0.0, MAX_SPEED);
        self.angle += steer * TURN * dt * (self.speed / MAX_SPEED).min(1.0);

        let prev = self.pos;
        self.pos = self.pos + Vec2::from_angle(self.angle) * (self.speed * dt);
        let moved = self.pos.dist(prev);
        self.dist += moved;
        self.time += dt;

        let mut near = f32::MAX;
        for (a, b) in track.walls.iter() {
            let d = point_seg_dist(self.pos, *a, *b);
            if d < near { near = d; }
        }
        if near < CAR_RADIUS {
            self.alive = false;
            return;
        }

        let g = track.gates[self.gate];
        if seg_seg(prev, self.pos, g.0, g.1) {
            let passed = self.gate;
            self.gate = (self.gate + 1) % track.gates.len();
            self.fitness += 1.0;
            if passed == 0 { self.laps += 1; }
        }

        if moved < 0.05 { self.idle += dt; } else { self.idle = 0.0; }
        if self.idle > 1.5 || self.time > MAX_TIME {
            self.alive = false;
        }
    }

    // Очки для отбора: чекпоинты + небольшой вклад пройденного пути (градиент на старте эволюции).
    pub fn score(&self) -> f32 { self.fitness + 0.0008 * self.dist }
}
