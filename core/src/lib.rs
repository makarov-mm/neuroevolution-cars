pub mod math;
pub mod nn;
pub mod track;
pub mod car;
pub mod population;

#[cfg(test)]
mod tests {
    use crate::car::Car;
    use crate::math::*;
    use crate::nn::Network;
    use crate::population::Population;
    use crate::track::Track;

    #[test]
    fn ray_hits_segment_ahead() {
        let o = Vec2::new(0.0, 0.0);
        let d = Vec2::new(1.0, 0.0);
        let t = ray_segment(o, d, Vec2::new(5.0, -1.0), Vec2::new(5.0, 1.0));
        assert!(t.is_some());
        assert!((t.unwrap() - 5.0).abs() < 1e-4);
    }

    #[test]
    fn ray_misses_behind() {
        let o = Vec2::new(0.0, 0.0);
        let d = Vec2::new(1.0, 0.0);
        assert!(ray_segment(o, d, Vec2::new(-5.0, -1.0), Vec2::new(-5.0, 1.0)).is_none());
    }

    #[test]
    fn segments_cross() {
        assert!(seg_seg(
            Vec2::new(0.0, 0.0), Vec2::new(2.0, 2.0),
            Vec2::new(0.0, 2.0), Vec2::new(2.0, 0.0)
        ));
        assert!(!seg_seg(
            Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0),
            Vec2::new(0.0, 1.0), Vec2::new(1.0, 1.0)
        ));
    }

    #[test]
    fn point_segment_distance() {
        let d = point_seg_dist(Vec2::new(0.0, 3.0), Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.0));
        assert!((d - 3.0).abs() < 1e-4);
    }

    #[test]
    fn genome_length_matches() {
        let sizes = [6usize, 8, 2];
        assert_eq!(Network::genome_len(&sizes), 6 * 8 + 8 + 8 * 2 + 2);
    }

    #[test]
    fn forward_shapes_and_bounds() {
        let mut rng = Rng::new(7);
        let net = Network::random(&[6, 8, 2], &mut rng);
        let out = net.forward(&[0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
        assert_eq!(out.len(), 2);
        for v in out {
            assert!(v.is_finite() && v >= -1.0 && v <= 1.0);
        }
    }

    #[test]
    fn track_is_well_formed() {
        let t = Track::default_loop();
        assert_eq!(t.gates.len(), 48);
        assert_eq!(t.walls.len(), 96);
        assert!(t.max.x > t.min.x && t.max.y > t.min.y);
    }

    #[test]
    fn car_does_not_die_instantly_at_start() {
        let t = Track::default_loop();
        let mut rng = Rng::new(1);
        let mut c = Car::new(Network::random(&[6, 8, 2], &mut rng), t.start, t.start_dir);
        c.update(&t, 1.0 / 60.0);
        assert!(c.alive);
        assert!(c.score().is_finite());
    }

    #[test]
    fn evolution_runs_and_improves_distance() {
        let t = Track::default_loop();
        let mut pop = Population::new(t, 120, 42);

        // прогоняем несколько поколений
        for _ in 0..12 {
            let mut guard = 0;
            loop {
                if pop.step(1.0 / 60.0) { break; }
                guard += 1;
                if guard > 5000 { break; }
            }
            pop.evolve();
        }

        assert!(pop.generation >= 12);
        assert!(pop.best_ever.is_finite());
        // хотя бы кто-то проезжает дистанцию (score > 0)
        assert!(pop.best_ever > 0.0, "best_ever = {}", pop.best_ever);
        // история не пустая и значения конечные
        assert!(pop.history.iter().all(|v| v.is_finite()));
    }
}
