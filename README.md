# Neuroevolution Cars (Rust)

[![license MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![Rust edition 2024](https://img.shields.io/badge/Rust%20edition-2024-383838?logo=rust&logoColor=white)
![Macroquad](https://img.shields.io/badge/Macroquad-363636)

[![GitHub Sponsors](https://img.shields.io/github/sponsors/makarov-mm?style=flat&logo=github)](https://github.com/sponsors/makarov-mm)
[![LinkedIn](https://img.shields.io/badge/LinkedIn-0A66C2?logo=linkedin&logoColor=white)](https://www.linkedin.com/in/makarov-mm/)
[![Threads](https://img.shields.io/badge/Threads-000000?logo=threads&logoColor=white)](https://www.threads.net/@m.m.makarov)
[![Instagram](https://img.shields.io/badge/Instagram-E4405F?logo=instagram&logoColor=white)](https://www.instagram.com/m.m.makarov/)

A live, top-down simulation where a population of cars **learns to drive a track on
its own** - no training data, no labels. Each car has a tiny neural network for a
brain and five distance sensors for eyes; a genetic algorithm breeds the next
generation from whoever drove furthest. You watch them go from crashing instantly to
completing clean laps over a few dozen generations.

Rendering is done with [macroquad](https://macroquad.rs). The "brain" — neural net,
genetic algorithm, car physics and ray casting — lives in a separate, dependency-free
crate that also runs headless, so a seed reproduces a run exactly.

## What you see

- The track (asphalt band with bright borders) and faint checkpoint gates.
- The whole population driving at once; the current leader is gold and shows its
  sensor rays and a fading trail. The lead only changes hands when another car is a
  whole gate ahead (or the leader crashes), so the gold car does not flicker between
  cars running neck and neck.
- A HUD with generation, alive count, the leader's gates and laps, the best score
  ever, plus a best-score-per-generation graph.

## Screenshot
![Screenshot](screenshot.png)  

## Requirements

- A stable Rust toolchain, 1.85 or newer (edition 2024).
- A GPU with OpenGL (macroquad). On **Linux** you may need the usual dev libraries:
  `sudo apt install libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.
  On Windows and macOS nothing extra is required.

## Run

```
cargo run --release
```

`cargo run` launches the visual app (it is the workspace's default member).

Controls:

| Key | Action |
|-----|--------|
| Space | Pause / resume |
| Up / Down (or +/−) | Simulation speed ×1…×20 |
| F | Follow the leader (zoom in) |
| R | Start a fresh run with a new seed |
| Esc | Quit |

### Watch it learn without a window

```
cargo run -p evo_core --release --example headless
```

Prints the best score, gates passed and laps per generation to the terminal.

## How it works

- **Brain** — a feedforward network `6 → 8 → 2` with tanh activations. Inputs: five
  normalized sensor distances + current speed. Outputs: steering and throttle.
- **Senses** — five rays cast from the car against the track walls (−70°…+70°),
  normalized by sensor range.
- **Body** — simple arcade physics: throttle changes speed (with drag and a cap),
  steering turns the car proportionally to speed, then it moves.
- **Fitness** — number of ordered checkpoint gates passed, plus a small term for raw
  distance travelled (so even the first random generation gets a usable gradient
  before anyone reaches a gate). Cars die on wall contact, on idling, or on timeout.
- **Evolution** — sort by fitness, keep the top 10% as elites, add a couple of random
  "immigrants" for diversity, then fill the rest with uniform crossover between two
  parents drawn from the better half, followed by Gaussian mutation.

## Tuning

| What | Where |
|------|-------|
| Population size, sim defaults | `app/src/main.rs` (`POPULATION`, `sim_speed`) |
| Physics, sensors, fitness, timeouts | `core/src/car.rs` (constants) |
| Network shape | `core/src/population.rs` (`BRAIN_SIZES`) |
| Mutation rate / strength, elitism, immigrants | `core/src/population.rs` (constants) |
| Track shape and width | `core/src/track.rs` (`default_loop`) |

## Layout

```
neuroevolution-cars/
├─ core/                 # no external deps
│  ├─ src/math.rs        # Vec2, Segment, PRNG, ray/segment geometry
│  ├─ src/nn.rs          # feedforward net + crossover + mutation
│  ├─ src/track.rs       # walls (with bounding circles) + checkpoint gates from a centerline
│  ├─ src/car.rs         # sensors, physics, fitness
│  ├─ src/population.rs  # the genetic algorithm
│  └─ examples/headless.rs
└─ app/                  # macroquad renderer (the binary)
   └─ src/main.rs        # camera, leader tracking, drawing, HUD
```

---

> The `core` crate is deterministic: the same seed gives the same run, and the
> headless example shows evolution actually learns (cars reach multiple laps within
> ~10 generations). The `app` builds against macroquad 0.4.

## Support

If you found this project interesting or useful, you can [support my work on GitHub Sponsors](https://github.com/sponsors/makarov-mm).