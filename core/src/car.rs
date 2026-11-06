//! One car: five distance sensors, a network for a brain, arcade physics,
//! and the checkpoint bookkeeping its fitness is made of.

use crate::math::{Segment, Vec2};
use crate::nn::Network;
use crate::track::Track;

pub const SENSOR_COUNT: usize = 5;
/// Sensor directions relative to the heading, radians.
pub const SENSOR_ANGLES: [f32; SENSOR_COUNT] = [-1.22, -0.6, 0.0, 0.6, 1.22];
pub const SENSOR_RANGE: f32 = 220.0;

/// Network inputs: the sensors plus the normalized speed.
pub const INPUTS: usize = SENSOR_COUNT + 1;
/// Network outputs: steering and throttle, both in `[-1, 1]`.
pub const OUTPUTS: usize = 2;

pub const MAX_SPEED: f32 = 240.0;
pub const ACCELERATION: f32 = 320.0;
pub const DRAG: f32 = 0.992;
pub const TURN_RATE: f32 = 3.0;
pub const CAR_RADIUS: f32 = 7.0;
/// A car is retired after this long, however well it drives.
pub const MAX_TIME: f32 = 22.0;
/// ... and after standing still for this long.
pub const MAX_IDLE: f32 = 1.5;
const IDLE_DISTANCE: f32 = 0.05;
/// Weight of the raw distance in the score: a gradient for the first,
/// random generation before anyone reaches a gate.
const DISTANCE_WEIGHT: f32 = 0.0008;

#[derive(Clone, Debug)]
pub struct Car {
    pub brain: Network,
    pub pos: Vec2,
    pub angle: f32,
    pub speed: f32,
    pub alive: bool,
    /// Checkpoint gates passed in order (the main fitness term).
    pub gates_passed: u32,
    /// Index of the gate to cross next.
    pub next_gate: usize,
    pub laps: u32,
    /// Normalized sensor readings, 1.0 = nothing within range.
    pub sensors: [f32; SENSOR_COUNT],
    pub time: f32,
    idle: f32,
    distance: f32,
}

impl Car {
    /// # Panics
    /// If the brain's layer sizes do not match [`INPUTS`] and [`OUTPUTS`].
    #[must_use]
    pub fn new(brain: Network, start: Vec2, dir: Vec2) -> Self {
        assert_eq!(brain.input_len(), INPUTS);
        assert_eq!(brain.output_len(), OUTPUTS);
        Car {
            brain,
            pos: start,
            angle: dir.angle(),
            speed: 0.0,
            alive: true,
            gates_passed: 0,
            next_gate: 1, // gate 0 is the start line the car stands on
            laps: 0,
            sensors: [1.0; SENSOR_COUNT],
            time: 0.0,
            idle: 0.0,
            distance: 0.0,
        }
    }

    /// Casts the sensor rays against the walls.
    pub fn sense(&mut self, track: &Track) {
        let forward = Vec2::from_angle(self.angle);
        let reachable = track.walls.iter().filter(|w| w.within(self.pos, SENSOR_RANGE));
        for (reading, offset) in self.sensors.iter_mut().zip(SENSOR_ANGLES) {
            let dir = forward.rotated(offset);
            let nearest =
                reachable.clone().filter_map(|w| w.segment.ray_hit(self.pos, dir)).fold(SENSOR_RANGE, f32::min);
            *reading = nearest / SENSOR_RANGE;
        }
    }

    /// One simulation step: sense, think, move, collide, score.
    pub fn update(&mut self, track: &Track, dt: f32) {
        if !self.alive {
            return;
        }
        self.sense(track);

        let mut input = [0.0f32; INPUTS];
        input[..SENSOR_COUNT].copy_from_slice(&self.sensors);
        input[SENSOR_COUNT] = self.speed / MAX_SPEED;
        let mut output = [0.0f32; OUTPUTS];
        self.brain.forward(&input, &mut output);
        let [steer, throttle] = output;

        self.speed = ((self.speed + throttle * ACCELERATION * dt) * DRAG).clamp(0.0, MAX_SPEED);
        self.angle += steer * TURN_RATE * dt * (self.speed / MAX_SPEED).min(1.0);

        let prev = self.pos;
        self.pos += Vec2::from_angle(self.angle) * (self.speed * dt);
        let moved = self.pos.distance(prev);
        self.distance += moved;
        self.time += dt;

        let hit_wall =
            track.walls.iter().any(|w| w.within(self.pos, CAR_RADIUS) && w.segment.distance_to(self.pos) < CAR_RADIUS);
        if hit_wall {
            self.alive = false;
            return;
        }

        if Segment::new(prev, self.pos).crosses(track.gates[self.next_gate]) {
            if self.next_gate == 0 {
                self.laps += 1;
            }
            self.next_gate = (self.next_gate + 1) % track.gates.len();
            self.gates_passed += 1;
        }

        self.idle = if moved < IDLE_DISTANCE { self.idle + dt } else { 0.0 };
        if self.idle > MAX_IDLE || self.time > MAX_TIME {
            self.alive = false;
        }
    }

    /// Selection score: gates passed plus a small share of the distance.
    #[must_use]
    pub fn score(&self) -> f32 {
        self.gates_passed as f32 + DISTANCE_WEIGHT * self.distance
    }
}
