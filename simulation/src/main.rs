#[derive(Clone, Copy)]
struct Vector2D {
    x: f64,
    y: f64,
}

impl Vector2D {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    fn magnitude(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
    fn scale(&self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s)
    }
    fn add(&self, v: &Vector2D) -> Self {
        Self::new(self.x + v.x, self.y + v.y)
    }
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
}

fn main() {
    let mut foo_planet: Planet = Planet {
        position: Vector2D::new(3.0, 4.0),
        velocity: Vector2D::new(0.0, 0.0),
        acceleration: Vector2D::new(0.0, 0.0),
    };

    println!("The radius of foo_planet is {}", foo_planet.radius());
    foo_planet.advance(1.0);
    println!("The new radius of foo_planet is {}", foo_planet.radius());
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
    fn magnitude_test() {
        let test_vector: Vector2D = Vector2D::new(3.0, 4.0);

        assert!((test_vector.magnitude() - 5.0).abs() < 1e-10);
    }
    #[test]
    fn scale_test() {
        let test_vector: Vector2D = Vector2D::new(3.0, 4.0);
        let scaled_vector: Vector2D = test_vector.scale(2.0);

        assert!((scaled_vector.x - 6.0).abs() < 1e-10);
        assert!((scaled_vector.y - 8.0).abs() < 1e-10);
    }
    #[test]
    fn add_test() {
        let test_vector: Vector2D = Vector2D::new(3.0, 4.0);
        let add_vector: Vector2D = Vector2D::new(1.0, 2.0);
        let result_vector: Vector2D = test_vector.add(&add_vector);

        assert!((result_vector.x - 4.0).abs() < 1e-10);
        assert!((result_vector.y - 6.0).abs() < 1e-10);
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
}
