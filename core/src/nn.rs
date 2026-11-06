//! A small fully connected network with tanh units, stored as one flat
//! genome so that crossover and mutation are plain operations on a slice.

use crate::math::Rng;

/// Widest layer a network may have; `forward` works in stack buffers.
pub const MAX_LAYER_WIDTH: usize = 64;

#[derive(Clone, Debug)]
pub struct Network {
    sizes: Vec<usize>,
    /// Layer by layer, unit by unit: the unit's `in` weights, then its bias.
    genome: Vec<f32>,
}

impl Network {
    /// Number of genes a network with these layer sizes has.
    #[must_use]
    pub fn genome_len(sizes: &[usize]) -> usize {
        sizes.windows(2).map(|w| w[0] * w[1] + w[1]).sum()
    }

    /// Uniform random weights in `[-1, 1)`.
    ///
    /// # Panics
    /// If there are fewer than two layers or one is wider than [`MAX_LAYER_WIDTH`].
    #[must_use]
    pub fn random(sizes: &[usize], rng: &mut Rng) -> Self {
        assert!(
            sizes.len() >= 2 && sizes.iter().all(|&n| (1..=MAX_LAYER_WIDTH).contains(&n)),
            "bad layer sizes {sizes:?}"
        );
        let genome = (0..Self::genome_len(sizes)).map(|_| rng.range(-1.0, 1.0)).collect();
        Self { sizes: sizes.to_vec(), genome }
    }

    #[must_use]
    pub fn sizes(&self) -> &[usize] {
        &self.sizes
    }

    #[must_use]
    pub fn genome(&self) -> &[f32] {
        &self.genome
    }

    #[must_use]
    pub fn input_len(&self) -> usize {
        self.sizes[0]
    }

    #[must_use]
    pub fn output_len(&self) -> usize {
        self.sizes[self.sizes.len() - 1]
    }

    /// Runs the network; `output` must hold `output_len()` values.
    /// No allocation: activations live in two stack buffers.
    pub fn forward(&self, input: &[f32], output: &mut [f32]) {
        debug_assert_eq!(input.len(), self.input_len());
        debug_assert_eq!(output.len(), self.output_len());
        let mut a = [0.0f32; MAX_LAYER_WIDTH];
        let mut b = [0.0f32; MAX_LAYER_WIDTH];
        a[..input.len()].copy_from_slice(input);

        let mut genes = self.genome.as_slice();
        for w in self.sizes.windows(2) {
            let (n_in, n_out) = (w[0], w[1]);
            for out in &mut b[..n_out] {
                let (unit, rest) = genes.split_at(n_in + 1); // n_in weights, then the bias
                genes = rest;
                let sum = unit[..n_in].iter().zip(&a[..n_in]).fold(0.0f32, |s, (w, x)| s + x * w);
                *out = (sum + unit[n_in]).tanh();
            }
            a[..n_out].copy_from_slice(&b[..n_out]);
        }
        output.copy_from_slice(&a[..output.len()]);
    }

    /// Uniform crossover: every gene comes from either parent with equal odds.
    #[must_use]
    pub fn crossover(p: &Network, q: &Network, rng: &mut Rng) -> Network {
        let genome = p.genome.iter().zip(&q.genome).map(|(&a, &b)| if rng.unit() < 0.5 { a } else { b }).collect();
        Network { sizes: p.sizes.clone(), genome }
    }

    /// Adds Gaussian noise of `strength` to each gene with probability `rate`.
    pub fn mutate(&mut self, rate: f32, strength: f32, rng: &mut Rng) {
        for g in &mut self.genome {
            if rng.unit() < rate {
                *g = (*g + rng.gaussian() * strength).clamp(-3.0, 3.0);
            }
        }
    }
}
