use simulation::vectors::Vector2D;

// Constants
const GRAVITATIONAL_CONSTANT: f64 = 1.0;

#[derive(Debug)]
enum ValueErrors {
    DivideByZero,
    NonFiniteValue,
}

struct Planet {
    position: Vector2D,
    velocity: Vector2D,
    acceleration: Vector2D,
}

impl Planet {
    fn new(position: Vector2D, velocity: Vector2D, acceleration: Vector2D) -> Self {
        Self {
            position,
            velocity,
            acceleration,
        }
    }
    fn from_components(
        x_pos: f64,
        y_pos: f64,
        x_vel: f64,
        y_vel: f64,
        x_acc: f64,
        y_acc: f64,
    ) -> Self {
        Self::new(
            Vector2D { x: x_pos, y: y_pos },
            Vector2D { x: x_vel, y: y_vel },
            Vector2D { x: x_acc, y: y_acc },
        )
    }
    fn radius(&self) -> f64 {
        self.position.magnitude()
    }
    fn displace(&mut self, dt: f64) {
        self.position = self.position.add(&self.velocity.scale(dt));
    }
    fn accelerate(&mut self, dt: f64) {
        self.velocity = self.velocity.add(&self.acceleration.scale(dt));
    }
    fn advance(&mut self, dt: f64) {
        self.accelerate(dt);
        self.displace(dt);
    }
    fn update_then_advance(&mut self, dt: f64) -> Result<(), ValueErrors> {
        self.update_gravitational_acceleration()?;
        self.advance(dt);
        Ok(())
    }
    fn get_force_scalar(&self) -> Result<f64, ValueErrors> {
        let radius = self.radius();
        if radius < 1e-10 {
            return Err(ValueErrors::DivideByZero);
        }
        if !radius.is_finite() {
            return Err(ValueErrors::NonFiniteValue);
        }
        Ok(-GRAVITATIONAL_CONSTANT / radius.powi(3))
    }
    fn update_gravitational_acceleration(&mut self) -> Result<(), ValueErrors> {
        let force_scalar = self.get_force_scalar()?;
        self.acceleration = self.position.scale(force_scalar);
        Ok(())
    }
}

fn main() {
    let mut foo_planet: Planet = Planet {
        position: Vector2D::new(1.0, 0.0),
        velocity: Vector2D::new(0.0, 1.0),
        acceleration: Vector2D::new(0.0, 0.0),
    };

    let timestep = 2.0 * std::f64::consts::PI / 240.0;
    let mut max_radial_drift: f64 = 0.0;

    for i in 0..240 {
        match foo_planet.update_then_advance(timestep) {
            Ok(_) => {
                max_radial_drift = max_radial_drift.max((foo_planet.radius() - 1.0).abs());
                if (i % 60) == 59 {
                    println!(
                        "Iteration {}: Position: ({}, {}), Velocity: ({}, {}), Acceleration: ({}, {})",
                        i,
                        foo_planet.position.x,
                        foo_planet.position.y,
                        foo_planet.velocity.x,
                        foo_planet.velocity.y,
                        foo_planet.acceleration.x,
                        foo_planet.acceleration.y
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
    fn planet_new_test() {
        let planet_test: Planet = Planet::new(
            Vector2D::new(2.0, 3.0),
            Vector2D::new(1.0, -1.0),
            Vector2D::new(0.0, 0.0),
        );

        assert_eq!(2.0, planet_test.position.x);
        assert_eq!(3.0, planet_test.position.y);
        assert_eq!(1.0, planet_test.velocity.x);
        assert_eq!(-1.0, planet_test.velocity.y);
    }
    #[test]
    fn planet_component_test() {
        let x_pos: f64 = 7.0;
        let y_pos: f64 = 4.3;
        let x_vel: f64 = 1.0;
        let y_vel: f64 = 0.0;
        let x_acc: f64 = 1.0;
        let y_acc: f64 = -1.0;

        let planet_test: Planet = Planet::from_components(x_pos, y_pos, x_vel, y_vel, x_acc, y_acc);

        assert_eq!(7.0, planet_test.position.x);
        assert_eq!(4.3, planet_test.position.y);
        assert_eq!(1.0, planet_test.velocity.x);
        assert_eq!(0.0, planet_test.velocity.y);
        assert_eq!(1.0, planet_test.acceleration.x);
        assert_eq!(-1.0, planet_test.acceleration.y);
    }
    #[test]
    fn radius_test() {
        let rad_planet: Planet = Planet {
            position: Vector2D::new(3.0, 4.0),
            velocity: Vector2D::new(0.0, 0.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };
        assert!((rad_planet.radius() - 5.0).abs() < 1e-10);
    }
    #[test]
    fn radius_ownership_test() {
        let rad_planet: Planet = Planet {
            position: Vector2D::new(3.0, 4.0),
            velocity: Vector2D::new(0.0, 0.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };
        rad_planet.radius();
        rad_planet.radius(); // should not throw an error
    }

    #[test]
    fn displacement_test() {
        let mut dis_planet: Planet = Planet {
            position: Vector2D::new(3.0, 4.0),
            velocity: Vector2D::new(1.0, 1.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };
        dis_planet.displace(1.0);
        assert!((dis_planet.position.x - 4.0).abs() < 1e-10);
        assert!((dis_planet.position.y - 5.0).abs() < 1e-10);
    }
    #[test]
    fn advance_test_whole() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(3.0, 4.0),
            velocity: Vector2D::new(1.0, 1.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };

        adv_planet.advance(1.0);
        assert!(
            (adv_planet.position.x - 4.0).abs() < 1e-10,
            "Got {}{}",
            (adv_planet.position.x - 4.0).abs(),
            " instead of 0.0"
        );
        assert!((adv_planet.position.y - 5.0).abs() < 1e-10);
    }
    #[test]
    fn advance_test_decimal() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(3.0, 4.0),
            velocity: Vector2D::new(-1.0, 2.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };

        adv_planet.advance(0.5);
        assert!((adv_planet.position.x - 2.5).abs() < 1e-10);
        assert!((adv_planet.position.y - 5.0).abs() < 1e-10);
    }
    #[test]
    fn advance_test_negative() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(3.0, 4.0),
            velocity: Vector2D::new(-1.0, -2.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };

        adv_planet.advance(1.0);
        assert!((adv_planet.position.x - 2.0).abs() < 1e-10);
        assert!((adv_planet.position.y - 2.0).abs() < 1e-10);
    }
    #[test]
    fn advance_test_zero() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(3.0, 4.0),
            velocity: Vector2D::new(1.0, 1.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };

        adv_planet.advance(1.0);
        assert!((adv_planet.position.x - 4.0).abs() < 1e-10);
        assert!((adv_planet.position.y - 5.0).abs() < 1e-10);
        adv_planet.advance(0.0);
        assert!((adv_planet.position.x - 4.0).abs() < 1e-10);
        assert!((adv_planet.position.y - 5.0).abs() < 1e-10);
    }
    #[test]
    fn advance_test_acceleration() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(3.0, 4.0),
            velocity: Vector2D::new(2.0, -1.0),
            acceleration: Vector2D::new(0.0, -2.0),
        };

        adv_planet.advance(0.5);
        assert!((adv_planet.position.x - 4.0).abs() < 1e-10);
        assert!((adv_planet.position.y - 3.0).abs() < 1e-10);
        assert!((adv_planet.velocity.x - 2.0).abs() < 1e-10);
        assert!((adv_planet.velocity.y - -2.0).abs() < 1e-10);
        assert!((adv_planet.acceleration.x - 0.0).abs() < 1e-10);
        assert!((adv_planet.acceleration.y - -2.0).abs() < 1e-10);
    }
    #[test]
    fn axis_aligned_gravity_test() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(2.0, 0.0),
            velocity: Vector2D::new(0.0, 0.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };

        assert!(adv_planet.update_gravitational_acceleration().is_ok());
        assert!((adv_planet.acceleration.x - -0.25).abs() < 1e-10);
        assert!((adv_planet.acceleration.y - 0.0).abs() < 1e-10);
    }
    #[test]
    fn diagonal_gravity_test() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(3.0, 4.0),
            velocity: Vector2D::new(0.0, 0.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };

        assert!(adv_planet.update_gravitational_acceleration().is_ok());
        assert!((adv_planet.acceleration.x - -0.024).abs() < 1e-10);
        assert!((adv_planet.acceleration.y - -0.032).abs() < 1e-10);
    }
    #[test]
    fn origin_gravity_test() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(0.0, 0.0),
            velocity: Vector2D::new(0.0, 0.0),
            acceleration: Vector2D::new(5.0, 7.0),
        };

        assert!(matches!(
            adv_planet.update_gravitational_acceleration(),
            Err(ValueErrors::DivideByZero)
        ));
        assert!((adv_planet.acceleration.x - 5.0).abs() < 1e-10);
        assert!((adv_planet.acceleration.y - 7.0).abs() < 1e-10);
    }
    #[test]
    fn non_finite_gravity_test() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(f64::NAN, 0.0),
            velocity: Vector2D::new(0.0, 0.0),
            acceleration: Vector2D::new(5.0, 7.0),
        };

        assert!(matches!(
            adv_planet.update_gravitational_acceleration(),
            Err(ValueErrors::NonFiniteValue)
        ));
        assert!((adv_planet.acceleration.x - 5.0).abs() < 1e-10);
        assert!((adv_planet.acceleration.y - 7.0).abs() < 1e-10);
    }
    #[test]
    fn update_then_advance_test() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(2.0, 0.0),
            velocity: Vector2D::new(0.0, 1.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };

        assert!(adv_planet.update_then_advance(0.5).is_ok());
        assert!((adv_planet.position.x - 1.9375).abs() < 1e-10);
        assert!((adv_planet.position.y - 0.5).abs() < 1e-10);
        assert!((adv_planet.velocity.x - -0.125).abs() < 1e-10);
        assert!((adv_planet.velocity.y - 1.0).abs() < 1e-10);
        assert!((adv_planet.acceleration.x - -0.25).abs() < 1e-10);
        assert!((adv_planet.acceleration.y - 0.0).abs() < 1e-10);
    }
    #[test]
    fn gravity_fail_perservation_test() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(0.0, 0.0),
            velocity: Vector2D::new(0.0, 1.0),
            acceleration: Vector2D::new(5.0, 7.0),
        };

        assert!(matches!(
            adv_planet.update_then_advance(0.5),
            Err(ValueErrors::DivideByZero)
        ));
        assert!((adv_planet.position.x - 0.0).abs() < 1e-10);
        assert!((adv_planet.position.y - 0.0).abs() < 1e-10);
        assert!((adv_planet.velocity.x - 0.0).abs() < 1e-10);
        assert!((adv_planet.velocity.y - 1.0).abs() < 1e-10);
        assert!((adv_planet.acceleration.x - 5.0).abs() < 1e-10);
        assert!((adv_planet.acceleration.y - 7.0).abs() < 1e-10);
    }
    #[test]
    fn circular_orbit_test() {
        let mut adv_planet: Planet = Planet {
            position: Vector2D::new(1.0, 0.0),
            velocity: Vector2D::new(0.0, 1.0),
            acceleration: Vector2D::new(0.0, 0.0),
        };

        let timestep = 2.0 * std::f64::consts::PI / 240.0;
        let mut max_radial_drift: f64 = 0.0;

        for i in 0..240 {
            assert!(adv_planet.update_then_advance(timestep).is_ok());
            max_radial_drift = max_radial_drift.max((adv_planet.radius() - 1.0).abs());
            if i == 59 {
                assert!(
                    (adv_planet.position.x - 0.0).abs() < 0.06,
                    "Got {} instead of 0.0",
                    adv_planet.position.x
                );
                assert!(
                    (adv_planet.position.y - 1.0).abs() < 0.06,
                    "Got {} instead of 1.0",
                    adv_planet.position.y
                );
            }
            if i == 119 {
                assert!(
                    (adv_planet.position.x - -1.0).abs() < 0.06,
                    "Got {} instead of -1.0",
                    adv_planet.position.x
                );
                assert!(
                    (adv_planet.position.y - 0.0).abs() < 0.06,
                    "Got {} instead of 0.0",
                    adv_planet.position.y
                );
            }
            if i == 179 {
                assert!(
                    (adv_planet.position.x - 0.0).abs() < 0.06,
                    "Got {} instead of 0.0",
                    adv_planet.position.x
                );
                assert!(
                    (adv_planet.position.y - -1.0).abs() < 0.06,
                    "Got {} instead of -1.0",
                    adv_planet.position.y
                );
            }
        }
        assert!((adv_planet.position.x - 1.0).abs() < 0.01);
        assert!((adv_planet.position.y - 0.0).abs() < 0.01);
        assert!(max_radial_drift < 0.02);
    }
}
