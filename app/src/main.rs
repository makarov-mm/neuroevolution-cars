use evo_core::car::{Car, SENSOR_ANGLES, SENSOR_RANGE};
use evo_core::math::Vec2 as V;
use evo_core::population::Population;
use evo_core::track::Track;
use macroquad::prelude::*;

const POP: usize = 150;
const DT: f32 = 1.0 / 60.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Neuroevolution Cars".to_owned(),
        window_width: 1280,
        window_height: 820,
        high_dpi: true,
        ..Default::default()
    }
}

// Камера: подгоняет трек под окно, опционально следит за лидером.
struct Cam {
    scale: f32,
    off: Vec2,
}

impl Cam {
    fn fit(track: &Track, follow: Option<V>) -> Cam {
        let (sw, sh) = (screen_width(), screen_height());
        let w = (track.max.x - track.min.x).max(1.0);
        let h = (track.max.y - track.min.y).max(1.0);
        let base = (sw / w).min(sh / h) * 0.9;

        match follow {
            None => {
                let center = vec2((track.min.x + track.max.x) * 0.5, (track.min.y + track.max.y) * 0.5);
                Cam { scale: base, off: vec2(sw * 0.5, sh * 0.5) - center * base }
            }
            Some(p) => {
                let scale = base * 2.4;
                Cam { scale, off: vec2(sw * 0.5, sh * 0.5) - vec2(p.x, p.y) * scale }
            }
        }
    }

    fn p(&self, v: V) -> Vec2 { vec2(v.x, v.y) * self.scale + self.off }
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

fn draw_car(cam: &Cam, pos: V, angle: f32, size: f32, color: Color) {
    let dir = V::from_angle(angle);
    let nose = cam.p(pos + dir * size);
    let l = cam.p(pos + dir.rotate(2.5) * (size * 0.75));
    let r = cam.p(pos + dir.rotate(-2.5) * (size * 0.75));
    draw_triangle(nose, l, r, color);
}

fn draw_track(cam: &Cam, track: &Track) {
    let n = track.inner.len();

    // дорожное полотно
    let road = Color::new(0.13, 0.14, 0.17, 1.0);
    for i in 0..n {
        let j = (i + 1) % n;
        let a = cam.p(track.inner[i]);
        let b = cam.p(track.outer[i]);
        let c = cam.p(track.outer[j]);
        let d = cam.p(track.inner[j]);
        draw_triangle(a, b, c, road);
        draw_triangle(a, c, d, road);
    }

    // чекпоинты — едва заметные
    let gate = Color::new(0.3, 0.34, 0.4, 0.25);
    for g in track.gates.iter() {
        let a = cam.p(g.0);
        let b = cam.p(g.1);
        draw_line(a.x, a.y, b.x, b.y, 1.0, gate);
    }

    // бортики
    let wall = Color::new(0.55, 0.85, 1.0, 1.0);
    for i in 0..n {
        let j = (i + 1) % n;
        let ia = cam.p(track.inner[i]);
        let ib = cam.p(track.inner[j]);
        let oa = cam.p(track.outer[i]);
        let ob = cam.p(track.outer[j]);
        draw_line(ia.x, ia.y, ib.x, ib.y, 2.5, wall);
        draw_line(oa.x, oa.y, ob.x, ob.y, 2.5, wall);
    }

    // стартовые ворота
    let s0 = cam.p(track.gates[0].0);
    let s1 = cam.p(track.gates[0].1);
    draw_line(s0.x, s0.y, s1.x, s1.y, 4.0, Color::new(0.3, 1.0, 0.4, 0.8));
}

fn draw_sensors(cam: &Cam, car: &Car) {
    let fwd = car.angle;
    for (k, off) in SENSOR_ANGLES.iter().enumerate() {
        let dir = V::from_angle(fwd + *off);
        let dist = car.sensors[k] * SENSOR_RANGE;
        let hit = car.pos + dir * dist;
        let a = cam.p(car.pos);
        let b = cam.p(hit);
        draw_line(a.x, a.y, b.x, b.y, 1.2, Color::new(0.2, 0.9, 1.0, 0.45));
        draw_circle(b.x, b.y, 3.0, Color::new(0.4, 1.0, 1.0, 0.9));
    }
}

fn draw_history(history: &[f32]) {
    if history.len() < 2 {
        return;
    }
    let (x0, y0, w, h) = (24.0, screen_height() - 130.0, 240.0, 90.0);
    draw_rectangle(x0 - 8.0, y0 - 8.0, w + 16.0, h + 24.0, Color::new(0.0, 0.0, 0.0, 0.35));
    let maxv = history.iter().cloned().fold(1.0f32, f32::max);
    let n = history.len();
    let mut prev: Option<Vec2> = None;
    for (i, v) in history.iter().enumerate() {
        let px = x0 + w * i as f32 / (n - 1) as f32;
        let py = y0 + h - h * (v / maxv);
        let pt = vec2(px, py);
        if let Some(pp) = prev {
            draw_line(pp.x, pp.y, pt.x, pt.y, 2.0, Color::new(1.0, 0.84, 0.2, 0.95));
        }
        prev = Some(pt);
    }
    draw_text("best fitness / generation", x0, y0 - 12.0, 16.0, Color::new(0.8, 0.8, 0.85, 1.0));
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut seed: u64 = 42;
    let mut pop = Population::new(Track::default_loop(), POP, seed);

    let mut paused = false;
    let mut sim_speed: i32 = 2;
    let mut follow = false;
    let mut trail: Vec<V> = Vec::with_capacity(160);

    loop {
        // ─ ввод ─
        if is_key_pressed(KeyCode::Space) { paused = !paused; }
        if is_key_pressed(KeyCode::F) { follow = !follow; }
        if is_key_pressed(KeyCode::R) {
            seed += 1;
            pop = Population::new(Track::default_loop(), POP, seed);
            trail.clear();
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Equal) {
            sim_speed = (sim_speed + 1).min(20);
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Minus) {
            sim_speed = (sim_speed - 1).max(1);
        }

        // ─ симуляция ─
        if !paused {
            for _ in 0..sim_speed {
                if pop.step(DT) {
                    pop.evolve();
                    trail.clear();
                    break;
                }
            }
        }

        let best = pop.best_index();
        let bp = pop.cars[best].pos;
        trail.push(bp);
        if trail.len() > 150 { trail.remove(0); }

        // ─ отрисовка ─
        clear_background(Color::new(0.05, 0.06, 0.08, 1.0));
        let cam = Cam::fit(&pop.track, if follow { Some(bp) } else { None });

        draw_track(&cam, &pop.track);

        // след лидера
        for i in 1..trail.len() {
            let a = cam.p(trail[i - 1]);
            let b = cam.p(trail[i]);
            let alpha = i as f32 / trail.len() as f32;
            draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(1.0, 0.84, 0.2, alpha * 0.5));
        }

        // машины (кроме лидера)
        for (i, c) in pop.cars.iter().enumerate() {
            if !c.alive || i == best {
                continue;
            }
            let col = hsv(360.0 * i as f32 / POP as f32, 0.6, 1.0);
            draw_car(&cam, c.pos, c.angle, 9.0, Color::new(col.r, col.g, col.b, 0.7));
        }

        // лидер + его сенсоры
        let bc = &pop.cars[best];
        if bc.alive {
            draw_sensors(&cam, bc);
        }
        draw_car(&cam, bc.pos, bc.angle, 12.0, Color::new(1.0, 0.84, 0.2, 1.0));

        // ─ HUD ─
        let txt = Color::new(0.92, 0.92, 0.95, 1.0);
        let lines = [
            format!("Generation: {}", pop.generation),
            format!("Alive: {}/{}", pop.alive(), POP),
            format!("Best now: {:.0}", pop.cars[best].fitness),
            format!("Best ever: {:.0}", pop.best_ever),
            format!("Laps (leader): {}", bc.laps),
            format!("Sim speed: x{}", sim_speed),
        ];
        for (i, s) in lines.iter().enumerate() {
            draw_text(s, 24.0, 36.0 + i as f32 * 26.0, 26.0, txt);
        }
        if paused {
            draw_text("PAUSED", screen_width() - 130.0, 40.0, 30.0, Color::new(1.0, 0.5, 0.3, 1.0));
        }

        draw_history(&pop.history);

        let help = "Space: pause   Up/Down: speed   F: follow leader   R: new run";
        draw_text(help, 24.0, screen_height() - 16.0, 20.0, Color::new(0.7, 0.7, 0.75, 1.0));

        next_frame().await;
    }
}
