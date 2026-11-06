// Evolution without graphics: prints how the best car of each generation did.
// Run: cargo run -p evo_core --release --example headless
use evo_core::{Population, Track};

const GENERATIONS: u32 = 40;
const POPULATION: usize = 150;
const SEED: u64 = 42;
const DT: f32 = 1.0 / 60.0;

fn main() {
    let mut pop = Population::new(Track::default_loop(), POPULATION, SEED);
    for generation in 1..=GENERATIONS {
        pop.run_generation(DT);
        let laps = pop.cars.iter().map(|c| c.laps).max().unwrap_or(0);
        let gates = pop.cars.iter().map(|c| c.gates_passed).max().unwrap_or(0);
        pop.evolve();
        println!("gen {generation:2}: best score {:6.1}  gates {gates:3}  laps {laps}", pop.last_best);
    }
    println!("best ever: {:.1}", pop.best_ever);
}
