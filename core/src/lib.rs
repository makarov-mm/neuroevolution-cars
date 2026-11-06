//! Dependency-free core of the neuroevolution demo: vector math and ray
//! casting, a small neural network, the track, the car and the genetic
//! algorithm that breeds better drivers.

pub mod car;
pub mod math;
pub mod nn;
pub mod population;
pub mod track;

pub use car::Car;
pub use math::{Rng, Segment, Vec2};
pub use nn::Network;
pub use population::Population;
pub use track::{Bounds, Track, Wall};
