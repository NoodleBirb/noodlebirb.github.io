use super::*;

#[test]
fn planet_new_test() {
    let planet_test: Planet =
        Planet::new(Vector2D::new(2.0, 3.0), Vector2D::new(1.0, -1.0)).unwrap();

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

    let planet_test: Planet = Planet::from_components(x_pos, y_pos, x_vel, y_vel).unwrap();

    assert_eq!(7.0, planet_test.position.x);
    assert_eq!(4.3, planet_test.position.y);
    assert_eq!(1.0, planet_test.velocity.x);
    assert_eq!(0.0, planet_test.velocity.y);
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
    let mut adv_planet: Planet =
        Planet::new(Vector2D::new(2.0, 0.0), Vector2D::new(0.0, 1.0)).unwrap();

    assert!(adv_planet.advance_then_update(0.5).is_ok());
    assert!((adv_planet.position.x - 1.9375).abs() < 1e-10);
    assert!((adv_planet.position.y - 0.5).abs() < 1e-10);
    assert!((adv_planet.velocity.x - -0.125).abs() < 1e-10);
    assert!((adv_planet.velocity.y - 1.0).abs() < 1e-10);
    assert!((adv_planet.acceleration.x - -0.2418331657264).abs() < 1e-10);
    assert!((adv_planet.acceleration.y - -0.0624085588971).abs() < 1e-10);
}
#[test]
fn gravity_fail_perservation_test() {
    let mut adv_planet: Planet =
        Planet::new(Vector2D::new(0.0, -1.0), Vector2D::new(0.0, 0.0)).unwrap();

    assert!(matches!(
        adv_planet.advance_then_update(1.0),
        Err(ValueErrors::DivideByZero)
    ));
    assert!((adv_planet.position.x - 0.0).abs() < 1e-10);
    assert!((adv_planet.position.y - -1.0).abs() < 1e-10);
    assert!((adv_planet.velocity.x - 0.0).abs() < 1e-10);
    assert!((adv_planet.velocity.y - 0.0).abs() < 1e-10);
    assert!((adv_planet.acceleration.x - 0.0).abs() < 1e-10);
    assert!((adv_planet.acceleration.y - 1.0).abs() < 1e-10);
}
