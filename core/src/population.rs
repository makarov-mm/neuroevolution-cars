//! The genetic algorithm: a generation of cars drives until the last one
//! dies, then the best drivers breed the next generation.

use crate::car::{Car, INPUTS, OUTPUTS};
use crate::math::Rng;
use crate::nn::Network;
use crate::track::Track;

/// Layer sizes of every brain: sensors + speed in, steering + throttle out.
pub const BRAIN_SIZES: [usize; 3] = [INPUTS, 8, OUTPUTS];
/// Share of the population carried over unchanged.
const ELITE_SHARE: usize = 10;
/// Fresh random networks added each generation for diversity.
const IMMIGRANTS: usize = 2;
const MUTATION_RATE: f32 = 0.12;
const MUTATION_STRENGTH: f32 = 0.5;

#[derive(Clone, Debug)]
pub struct Population {
    pub cars: Vec<Car>,
    pub track: Track,
    pub generation: u32,
    pub best_ever: f32,
    /// Best score of the generation that last finished.
    pub last_best: f32,
    /// Best score per finished generation.
    pub history: Vec<f32>,
    rng: Rng,
    size: usize,
}

impl Population {
    /// `size` random drivers on `track`; the same `seed` reproduces the run.
    ///
    /// # Panics
    /// If `size` is less than two.
    #[must_use]
    pub fn new(track: Track, size: usize, seed: u64) -> Self {
        assert!(size >= 2, "a population needs at least two cars");
        let mut rng = Rng::new(seed);
        let cars = (0..size)
            .map(|_| Car::new(Network::random(&BRAIN_SIZES, &mut rng), track.start, track.start_dir))
            .collect();
        Population { cars, track, generation: 1, best_ever: 0.0, last_best: 0.0, history: Vec::new(), rng, size }
    }

    /// Advances every car by `dt`; returns true once the generation is over.
    pub fn step(&mut self, dt: f32) -> bool {
        for car in &mut self.cars {
            car.update(&self.track, dt);
        }
        self.cars.iter().all(|c| !c.alive)
    }

    /// Runs the current generation to its end.
    pub fn run_generation(&mut self, dt: f32) {
        while !self.step(dt) {}
    }

    #[must_use]
    pub fn alive(&self) -> usize {
        self.cars.iter().filter(|c| c.alive).count()
    }

    /// Index of the car with the highest score (the first one on ties).
    #[must_use]
    pub fn best_index(&self) -> usize {
        self.cars
            .iter()
            .enumerate()
            .map(|(i, c)| (i, c.score()))
            .fold((0, f32::MIN), |best, (i, s)| if s > best.1 { (i, s) } else { best })
            .0
    }

    /// Breeds the next generation: elites are kept, a few immigrants are
    /// added, the rest are mutated crossovers of parents from the better half.
    pub fn evolve(&mut self) {
        let scores: Vec<f32> = self.cars.iter().map(Car::score).collect();
        let mut order: Vec<usize> = (0..self.cars.len()).collect();
        order.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));

        let best = scores[order[0]];
        self.last_best = best;
        self.best_ever = self.best_ever.max(best);
        self.history.push(best);

        let elite = (self.size / ELITE_SHARE).max(1);
        let pool = (self.size / 2).max(elite + 1);
        let mut brains: Vec<Network> = order.iter().take(elite).map(|&k| self.cars[k].brain.clone()).collect();
        while brains.len() < self.size && brains.len() < elite + IMMIGRANTS {
            brains.push(Network::random(&BRAIN_SIZES, &mut self.rng));
        }
        while brains.len() < self.size {
            let a = order[self.rng.below(pool)];
            let b = order[self.rng.below(pool)];
            let mut child = Network::crossover(&self.cars[a].brain, &self.cars[b].brain, &mut self.rng);
            child.mutate(MUTATION_RATE, MUTATION_STRENGTH, &mut self.rng);
            brains.push(child);
        }

        let (start, dir) = (self.track.start, self.track.start_dir);
        self.cars = brains.into_iter().map(|brain| Car::new(brain, start, dir)).collect();
        self.generation += 1;
    }
}
