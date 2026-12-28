use super::*;

#[test]
fn new_test() {
    let test_vector: Vector2D = Vector2D::new(3.0, 4.0);

    assert!((test_vector.x - 3.0).abs() < 1e-10);
    assert!((test_vector.y - 4.0).abs() < 1e-10);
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
fn scale_test_negative() {
    let test_vector: Vector2D = Vector2D::new(3.0, 4.0);
    let scaled_vector: Vector2D = test_vector.scale(-2.0);

    assert!((scaled_vector.x + 6.0).abs() < 1e-10);
    assert!((scaled_vector.y + 8.0).abs() < 1e-10);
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
fn add_test_negative() {
    let test_vector: Vector2D = Vector2D::new(3.0, 4.0);
    let add_vector: Vector2D = Vector2D::new(-1.0, -2.0);
    let result_vector: Vector2D = test_vector.add(&add_vector);

    assert!((result_vector.x - 2.0).abs() < 1e-10);
    assert!((result_vector.y - 2.0).abs() < 1e-10);
}
