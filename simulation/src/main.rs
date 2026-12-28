use simulation::errordefs::ValueErrors;
use simulation::planet::Planet;
use simulation::vectors::Vector2D;

fn main() {
    let mut foo_planet: Planet =
        Planet::new(Vector2D::new(1.0, 0.0), Vector2D::new(0.0, 1.0)).unwrap();

    let timestep = 2.0 * std::f64::consts::PI / 240.0;
    let mut max_radial_drift: f64 = 0.0;

    for i in 0..240 {
        match foo_planet.advance_then_update(timestep) {
            Ok(_) => {
                max_radial_drift = max_radial_drift.max((foo_planet.radius() - 1.0).abs());
                if (i % 60) == 59 {
                    println!(
                        "Iteration {}: Position: ({}, {}), Velocity: ({}, {}), Acceleration: ({}, {})",
                        i,
                        foo_planet.position().x,
                        foo_planet.position().y,
                        foo_planet.velocity().x,
                        foo_planet.velocity().y,
                        foo_planet.acceleration().x,
                        foo_planet.acceleration().y
                    );
                }
            }
            Err(error) => {
                println!("Error updating planet at iteration {}", i);
                println!("Error: {:?}", error);
                break;
            }
        }
    }
    println!("Max radial drift: {}", max_radial_drift);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circular_orbit_test() {
        let mut adv_planet: Planet =
            Planet::new(Vector2D::new(1.0, 0.0), Vector2D::new(0.0, 1.0)).unwrap();

        let timestep = 2.0 * std::f64::consts::PI / 240.0;
        let mut max_radial_drift: f64 = 0.0;

        for i in 0..240 {
            assert!(adv_planet.advance_then_update(timestep).is_ok());
            max_radial_drift = max_radial_drift.max((adv_planet.radius() - 1.0).abs());
            if i == 59 {
                assert!(
                    (adv_planet.position().x - 0.0).abs() < 0.06,
                    "Got {} instead of 0.0",
                    adv_planet.position().x
                );
                assert!(
                    (adv_planet.position().y - 1.0).abs() < 0.06,
                    "Got {} instead of 1.0",
                    adv_planet.position().y
                );
            }
            if i == 119 {
                assert!(
                    (adv_planet.position().x - -1.0).abs() < 0.06,
                    "Got {} instead of -1.0",
                    adv_planet.position().x
                );
                assert!(
                    (adv_planet.position().y - 0.0).abs() < 0.06,
                    "Got {} instead of 0.0",
                    adv_planet.position().y
                );
            }
            if i == 179 {
                assert!(
                    (adv_planet.position().x - 0.0).abs() < 0.06,
                    "Got {} instead of 0.0",
                    adv_planet.position().x
                );
                assert!(
                    (adv_planet.position().y - -1.0).abs() < 0.06,
                    "Got {} instead of -1.0",
                    adv_planet.position().y
                );
            }
        }
        assert!((adv_planet.position().x - 1.0).abs() < 0.01);
        assert!((adv_planet.position().y - 0.0).abs() < 0.01);
        assert!(max_radial_drift < 0.02);
    }
}
