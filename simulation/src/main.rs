use simulation::planet::Planet;
use simulation::simulation::FixedCenterSimulation;
use simulation::vectors::Vector2D;

fn main() {
    let foo_planet: Planet = Planet::new(Vector2D::new(1.0, 0.0), Vector2D::new(0.0, 1.0)).unwrap();
    let mut simulation = FixedCenterSimulation::new(foo_planet, 240, 1.0);
    let mut max_radial_drift: f64 = 0.0;

    for i in 0..240 {
        match simulation.step() {
            Ok(output_option) => match output_option {
                Some(output) => {
                    max_radial_drift =
                        max_radial_drift.max((output.position.magnitude() - 1.0).abs());
                    if (i % 60) == 59 {
                        println!("{output}");
                    }
                }
                None => {
                    println!("Simulation complete at iteration {}", i);
                    break;
                }
            },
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
    use simulation::simulation::FixedCenterOutput;
    use super::*;

    #[test]
    fn circular_orbit_test() {
        let adv_planet: Planet =
            Planet::new(Vector2D::new(1.0, 0.0), Vector2D::new(0.0, 1.0)).unwrap();
        let mut simulation = FixedCenterSimulation::new(adv_planet, 240, 1.0);
        let mut max_radial_drift: f64 = 0.0;
        let mut latest_output: Option<FixedCenterOutput> = None;

        for i in 0..240 {
            latest_output = simulation.step().unwrap();
            let latest_output_value = latest_output.unwrap();
            max_radial_drift =
                max_radial_drift.max((latest_output_value.position.magnitude() - 1.0).abs());
            if i == 59 {
                assert!(
                    (latest_output_value.position.x - 0.0).abs() < 0.06,
                    "Got {} instead of 0.0",
                    latest_output_value.position.x
                );
                assert!(
                    (latest_output_value.position.y - 1.0).abs() < 0.06,
                    "Got {} instead of 1.0",
                    latest_output_value.position.y
                );
            }
            if i == 119 {
                assert!(
                    (latest_output_value.position.x - -1.0).abs() < 0.06,
                    "Got {} instead of -1.0",
                    latest_output_value.position.x
                );
                assert!(
                    (latest_output_value.position.y - 0.0).abs() < 0.06,
                    "Got {} instead of 0.0",
                    latest_output_value.position.y
                );
            }
            if i == 179 {
                assert!(
                    (latest_output_value.position.x - 0.0).abs() < 0.06,
                    "Got {} instead of 0.0",
                    latest_output_value.position.x
                );
                assert!(
                    (latest_output_value.position.y - -1.0).abs() < 0.06,
                    "Got {} instead of -1.0",
                    latest_output_value.position.y
                );
            }
        }
        assert!(matches!(
            simulation.step().unwrap(),
            None
        ));
        assert!((latest_output.unwrap().position.x - 1.0).abs() < 0.01);
        assert!((latest_output.unwrap().position.y - 0.0).abs() < 0.01);
        assert!(max_radial_drift < 0.02);
    }
}
