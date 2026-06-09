// Прогон эволюции без графики — удобно проверить, что машины учатся.
// Запуск: cargo run -p evo_core --release --example headless
use evo_core::population::Population;
use evo_core::track::Track;

fn main() {
    let mut pop = Population::new(Track::default_loop(), 150, 42);
    for gen in 1..=40 {
        let mut guard = 0;
        while !pop.step(1.0 / 60.0) {
            guard += 1;
            if guard > 6000 { break; }
        }
        let laps = pop.cars.iter().map(|c| c.laps).max().unwrap_or(0);
        let gates = pop.cars.iter().map(|c| c.fitness as i32).max().unwrap_or(0);
        pop.evolve();
        println!("gen {:2}: best score {:6.1}  gates {:3}  laps {}", gen, pop.last_best, gates, laps);
    }
    println!("best ever: {:.1}", pop.best_ever);
}
