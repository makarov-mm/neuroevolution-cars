use crate::car::Car;
use crate::math::Rng;
use crate::nn::Network;
use crate::track::Track;

pub struct Population {
    pub cars: Vec<Car>,
    pub track: Track,
    pub generation: u32,
    pub best_ever: f32,
    pub last_best: f32,
    pub history: Vec<f32>,
    sizes: Vec<usize>,
    rng: Rng,
    size: usize,
}

impl Population {
    pub fn new(track: Track, size: usize, seed: u64) -> Self {
        let sizes = vec![6, 8, 2];
        let mut rng = Rng::new(seed);
        let cars = (0..size)
            .map(|_| Car::new(Network::random(&sizes, &mut rng), track.start, track.start_dir))
            .collect();
        Population {
            cars,
            track,
            generation: 1,
            best_ever: 0.0,
            last_best: 0.0,
            history: Vec::new(),
            sizes,
            rng,
            size,
        }
    }

    pub fn step(&mut self, dt: f32) -> bool {
        let mut all_dead = true;
        for c in self.cars.iter_mut() {
            c.update(&self.track, dt);
            if c.alive { all_dead = false; }
        }
        all_dead
    }

    pub fn alive(&self) -> usize { self.cars.iter().filter(|c| c.alive).count() }

    pub fn best_index(&self) -> usize {
        let mut bi = 0;
        let mut bs = f32::MIN;
        for (i, c) in self.cars.iter().enumerate() {
            let s = c.score();
            if s > bs { bs = s; bi = i; }
        }
        bi
    }

    pub fn evolve(&mut self) {
        let mut order: Vec<usize> = (0..self.cars.len()).collect();
        order.sort_by(|&a, &b| {
            self.cars[b].score().partial_cmp(&self.cars[a].score()).unwrap()
        });

        let best = self.cars[order[0]].score();
        self.last_best = best;
        if best > self.best_ever { self.best_ever = best; }
        self.history.push(best);

        let elite = (self.size / 10).max(1);
        let mut nets: Vec<Network> = Vec::with_capacity(self.size);
        for &k in order.iter().take(elite) {
            nets.push(self.cars[k].net.clone());
        }

        let pool = (self.size / 2).max(elite + 1);

        // пара случайных «иммигрантов» — поддерживают разнообразие
        for _ in 0..2 {
            if nets.len() >= self.size { break; }
            nets.push(Network::random(&self.sizes, &mut self.rng));
        }

        while nets.len() < self.size {
            let a = order[self.rng.below(pool)];
            let b = order[self.rng.below(pool)];
            let mut child = Network::crossover(&self.cars[a].net, &self.cars[b].net, &mut self.rng);
            child.mutate(0.12, 0.5, &mut self.rng);
            nets.push(child);
        }

        let (start, dir) = (self.track.start, self.track.start_dir);
        self.cars = nets.into_iter().map(|net| Car::new(net, start, dir)).collect();
        self.generation += 1;
    }
}
