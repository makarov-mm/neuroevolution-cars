//! The window: runs the evolution at an adjustable speed and draws the track,
//! the population, the leader's sensors and trail, and a HUD.

use std::collections::VecDeque;

use evo_core::car::{Car, SENSOR_ANGLES, SENSOR_RANGE};
use evo_core::math::Vec2 as W; // world coordinates; macroquad's Vec2 is screen space
use evo_core::{Population, Track};
use macroquad::prelude::*;

const POPULATION: usize = 150;
const DT: f32 = 1.0 / 60.0;
const MAX_SIM_SPEED: i32 = 20;
const TRAIL_LEN: usize = 150;

const BACKGROUND: Color = Color::new(0.05, 0.06, 0.08, 1.0);
const ROAD: Color = Color::new(0.13, 0.14, 0.17, 1.0);
const GATE: Color = Color::new(0.3, 0.34, 0.4, 0.25);
const WALL: Color = Color::new(0.55, 0.85, 1.0, 1.0);
const START_LINE: Color = Color::new(0.3, 1.0, 0.4, 0.8);
const SENSOR: Color = Color::new(0.2, 0.9, 1.0, 0.45);
const SENSOR_HIT: Color = Color::new(0.4, 1.0, 1.0, 0.9);
const LEADER: Color = Color::new(1.0, 0.84, 0.2, 1.0);
const TEXT: Color = Color::new(0.92, 0.92, 0.95, 1.0);
const TEXT_DIM: Color = Color::new(0.7, 0.7, 0.75, 1.0);
const PAUSED: Color = Color::new(1.0, 0.5, 0.3, 1.0);

fn window_conf() -> Conf {
    Conf {
        window_title: "Neuroevolution Cars".to_owned(),
        window_width: 1280,
        window_height: 820,
        high_dpi: true,
        ..Default::default()
    }
}

/// World-to-screen mapping: the whole track fitted into the window, or a
/// zoomed view centered on a point.
struct Camera {
    scale: f32,
    offset: Vec2,
}

impl Camera {
    fn fit(track: &Track, follow: Option<W>) -> Camera {
        let screen = vec2(screen_width(), screen_height());
        let size = track.bounds.size();
        let base = (screen.x / size.x.max(1.0)).min(screen.y / size.y.max(1.0)) * 0.9;
        let (scale, center) = match follow {
            None => (base, track.bounds.center()),
            Some(p) => (base * 2.4, p),
        };
        Camera { scale, offset: screen * 0.5 - vec2(center.x, center.y) * scale }
    }

    fn project(&self, v: W) -> Vec2 {
        vec2(v.x, v.y) * self.scale + self.offset
    }

    fn line(&self, a: W, b: W, thickness: f32, color: Color) {
        let (a, b) = (self.project(a), self.project(b));
        draw_line(a.x, a.y, b.x, b.y, thickness, color);
    }
}

/// The car on display: the best one, with hysteresis so the gold car and its
/// trail do not hop between cars that trade the lead every frame.
struct Leader {
    index: usize,
    trail: VecDeque<W>,
}

impl Leader {
    fn new() -> Self {
        Leader { index: 0, trail: VecDeque::with_capacity(TRAIL_LEN + 1) }
    }

    fn reset(&mut self) {
        self.index = 0;
        self.trail.clear();
    }

    fn update(&mut self, pop: &Population) {
        let best_alive = pop
            .cars
            .iter()
            .enumerate()
            .filter(|(_, c)| c.alive)
            .max_by(|a, b| a.1.score().total_cmp(&b.1.score()))
            .map(|(i, _)| i);
        let candidate = best_alive.unwrap_or_else(|| pop.best_index());
        let current = &pop.cars[self.index];
        // Switch when the current one died, or someone is a whole gate ahead.
        let switch =
            (!current.alive && pop.cars[candidate].alive) || pop.cars[candidate].score() >= current.score() + 1.0;
        if switch && candidate != self.index {
            self.index = candidate;
            self.trail.clear();
        }
        if self.trail.len() > TRAIL_LEN {
            self.trail.pop_front();
        }
        self.trail.push_back(pop.cars[self.index].pos);
    }

    fn car<'a>(&self, pop: &'a Population) -> &'a Car {
        &pop.cars[self.index]
    }
}

fn hsv(h: f32, s: f32, v: f32) -> Color {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color::new(r + m, g + m, b + m, 1.0)
}

fn draw_car(cam: &Camera, pos: W, angle: f32, size: f32, color: Color) {
    let dir = W::from_angle(angle);
    let nose = cam.project(pos + dir * size);
    let left = cam.project(pos + dir.rotated(2.5) * (size * 0.75));
    let right = cam.project(pos + dir.rotated(-2.5) * (size * 0.75));
    draw_triangle(nose, left, right, color);
}

fn draw_track(cam: &Camera, track: &Track) {
    let n = track.inner.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, b) = (cam.project(track.inner[i]), cam.project(track.outer[i]));
        let (c, d) = (cam.project(track.outer[j]), cam.project(track.inner[j]));
        draw_triangle(a, b, c, ROAD);
        draw_triangle(a, c, d, ROAD);
    }
    for gate in &track.gates {
        cam.line(gate.a, gate.b, 1.0, GATE);
    }
    for wall in &track.walls {
        cam.line(wall.segment.a, wall.segment.b, 2.5, WALL);
    }
    cam.line(track.gates[0].a, track.gates[0].b, 4.0, START_LINE);
}

fn draw_sensors(cam: &Camera, car: &Car) {
    for (reading, offset) in car.sensors.iter().zip(SENSOR_ANGLES) {
        let hit = car.pos + W::from_angle(car.angle + offset) * (reading * SENSOR_RANGE);
        cam.line(car.pos, hit, 1.2, SENSOR);
        let p = cam.project(hit);
        draw_circle(p.x, p.y, 3.0, SENSOR_HIT);
    }
}

fn draw_trail(cam: &Camera, trail: &VecDeque<W>) {
    let n = trail.len();
    for (i, pair) in trail.iter().zip(trail.iter().skip(1)).enumerate() {
        let alpha = (i + 1) as f32 / n as f32;
        cam.line(*pair.0, *pair.1, 2.0, Color::new(1.0, 0.84, 0.2, alpha * 0.5));
    }
}

fn draw_history(history: &[f32]) {
    if history.len() < 2 {
        return;
    }
    let (x0, y0, w, h) = (24.0, screen_height() - 130.0, 240.0, 90.0);
    draw_rectangle(x0 - 8.0, y0 - 8.0, w + 16.0, h + 24.0, Color::new(0.0, 0.0, 0.0, 0.35));
    let max = history.iter().copied().fold(1.0f32, f32::max);
    let n = history.len();
    let point = |i: usize, v: f32| vec2(x0 + w * i as f32 / (n - 1) as f32, y0 + h - h * (v / max));
    for (i, pair) in history.iter().zip(history.iter().skip(1)).enumerate() {
        let (a, b) = (point(i, *pair.0), point(i + 1, *pair.1));
        draw_line(a.x, a.y, b.x, b.y, 2.0, LEADER);
    }
    draw_text("best score / generation", x0, y0 - 12.0, 16.0, Color::new(0.8, 0.8, 0.85, 1.0));
    draw_text(format!("{max:.0}"), x0 + w - 30.0, y0 + 12.0, 14.0, TEXT_DIM);
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut seed: u64 = 42;
    let mut pop = Population::new(Track::default_loop(), POPULATION, seed);
    let mut leader = Leader::new();
    let mut paused = false;
    let mut sim_speed: i32 = 2;
    let mut follow = false;

    loop {
        // input
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::Space) {
            paused = !paused;
        }
        if is_key_pressed(KeyCode::F) {
            follow = !follow;
        }
        if is_key_pressed(KeyCode::R) {
            seed += 1;
            pop = Population::new(Track::default_loop(), POPULATION, seed);
            leader.reset();
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Equal) {
            sim_speed = (sim_speed + 1).min(MAX_SIM_SPEED);
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Minus) {
            sim_speed = (sim_speed - 1).max(1);
        }

        // simulation: a fixed time step, several per frame at higher speeds
        if !paused {
            for _ in 0..sim_speed {
                if pop.step(DT) {
                    pop.evolve();
                    leader.reset();
                    break;
                }
            }
        }
        leader.update(&pop);
        let star = leader.car(&pop);

        // drawing
        clear_background(BACKGROUND);
        let cam = Camera::fit(&pop.track, follow.then_some(star.pos));
        draw_track(&cam, &pop.track);
        draw_trail(&cam, &leader.trail);
        for (i, car) in pop.cars.iter().enumerate() {
            if car.alive && i != leader.index {
                let col = hsv(360.0 * i as f32 / POPULATION as f32, 0.6, 1.0);
                draw_car(&cam, car.pos, car.angle, 9.0, Color::new(col.r, col.g, col.b, 0.7));
            }
        }
        if star.alive {
            draw_sensors(&cam, star);
        }
        draw_car(&cam, star.pos, star.angle, 12.0, LEADER);

        // HUD
        let lines = [
            format!("Generation: {}", pop.generation),
            format!("Alive: {}/{}", pop.alive(), POPULATION),
            format!("Leader: {} gates, {} laps", star.gates_passed, star.laps),
            format!("Best score ever: {:.1}", pop.best_ever),
            format!("Sim speed: x{sim_speed}"),
        ];
        for (i, line) in lines.iter().enumerate() {
            draw_text(line, 24.0, 36.0 + i as f32 * 26.0, 26.0, TEXT);
        }
        if paused {
            draw_text("PAUSED", screen_width() - 130.0, 40.0, 30.0, PAUSED);
        }
        draw_history(&pop.history);
        draw_text(
            "Space: pause   Up/Down: speed   F: follow leader   R: new run   Esc: quit",
            24.0,
            screen_height() - 16.0,
            20.0,
            TEXT_DIM,
        );

        next_frame().await;
    }
}
