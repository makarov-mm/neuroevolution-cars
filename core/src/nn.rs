use crate::math::Rng;

#[derive(Clone)]
pub struct Network {
    pub sizes: Vec<usize>,
    pub w: Vec<f32>,
}

impl Network {
    pub fn genome_len(sizes: &[usize]) -> usize {
        let mut n = 0;
        for l in 0..sizes.len() - 1 {
            n += sizes[l] * sizes[l + 1] + sizes[l + 1];
        }
        n
    }

    pub fn random(sizes: &[usize], rng: &mut Rng) -> Self {
        let len = Self::genome_len(sizes);
        let mut w = Vec::with_capacity(len);
        for _ in 0..len { w.push(rng.range(-1.0, 1.0)); }
        Self { sizes: sizes.to_vec(), w }
    }

    pub fn forward(&self, input: &[f32]) -> Vec<f32> {
        let mut a = input.to_vec();
        let mut idx = 0;
        for l in 0..self.sizes.len() - 1 {
            let (ni, no) = (self.sizes[l], self.sizes[l + 1]);
            let mut out = vec![0.0f32; no];
            for j in 0..no {
                let mut sum = 0.0;
                for i in 0..ni {
                    sum += a[i] * self.w[idx];
                    idx += 1;
                }
                sum += self.w[idx];
                idx += 1;
                out[j] = sum.tanh();
            }
            a = out;
        }
        a
    }

    pub fn crossover(p: &Network, q: &Network, rng: &mut Rng) -> Network {
        let mut w = Vec::with_capacity(p.w.len());
        for k in 0..p.w.len() {
            w.push(if rng.unit() < 0.5 { p.w[k] } else { q.w[k] });
        }
        Network { sizes: p.sizes.clone(), w }
    }

    pub fn mutate(&mut self, rate: f32, strength: f32, rng: &mut Rng) {
        for g in self.w.iter_mut() {
            if rng.unit() < rate {
                *g = (*g + rng.gaussian() * strength).clamp(-3.0, 3.0);
            }
        }
    }
}
