# Neuroevolution Cars (Rust)

A live, top-down simulation where a population of cars **learns to drive a track on
its own** - no training data, no labels. Each car has a tiny neural network for a
brain and five distance sensors for eyes; a genetic algorithm breeds the next
generation from whoever drove furthest. You watch them go from crashing instantly to
completing clean laps over a few dozen generations.

Rendering is done with [macroquad](https://macroquad.rs). The "brain" — neural net,
genetic algorithm, car physics and ray casting — lives in a separate, dependency-free
crate that is fully unit-tested.

## What you see

- The track (asphalt band with bright borders) and faint checkpoint gates.
- The whole population driving at once; the current leader is gold and shows its
  sensor rays and a fading trail.
- A HUD with generation, alive count, current/best-ever fitness and the leader's lap
  count, plus a best-fitness-per-generation graph.

## Screenshot
![Screenshot](screenshot.png)  

## Requirements

- A recent stable Rust toolchain (Rust ≥ 1.80 recommended).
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

### Watch it learn without a window

```
cargo run -p evo_core --release --example headless
```

Prints the best score, gates passed and laps per generation to the terminal.

### Tests

```
cargo test -p evo_core
```

Covers the geometry (ray/segment, segment/segment, point/segment), the network
(genome size, output bounds), track construction, and a smoke test that evolution
runs and improves.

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
| Population size, sim defaults | `app/src/main.rs` (`POP`, `sim_speed`) |
| Physics, sensors, fitness, timeouts | `core/src/car.rs` (constants) |
| Network shape | `core/src/population.rs` (`sizes`) |
| Mutation rate / strength, elitism | `core/src/population.rs` (`evolve`) |
| Track shape and width | `core/src/track.rs` (`default_loop`) |

## Layout

```
neuroevolution-cars/
├─ core/                 # no external deps, unit-tested
│  ├─ src/math.rs        # Vec2, PRNG, ray/segment geometry
│  ├─ src/nn.rs          # feedforward net + crossover + mutation
│  ├─ src/track.rs       # walls + checkpoint gates from a centerline
│  ├─ src/car.rs         # sensors, physics, fitness
│  ├─ src/population.rs  # the genetic algorithm
│  └─ examples/headless.rs
└─ app/                  # macroquad renderer (the binary)
   └─ src/main.rs
```

---

> Notes on how this was built: the `core` crate is fully unit-tested and I verified
> evolution actually learns (cars reach multiple laps within ~10 generations). The
> `app` (macroquad) code type-checks against the macroquad 0.4 API, but I could **not
> run the window itself** in my environment (no display/GPU there). If anything in the
> rendering needs a small tweak on your machine, send me the error and I'll fix it.

## Support

If you found this project interesting or useful, you can support my work:

[![GitHub Sponsors](https://img.shields.io/github/sponsors/makarov-mm?style=flat&logo=github)](https://github.com/sponsors/makarov-mm)