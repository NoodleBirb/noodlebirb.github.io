use simulation::planet::Planet;
use simulation::simulation::FixedCenterSimulation;
use simulation::vectors::Vector2D;
use simulation::errordefs::ValueErrors;

struct MeasurementReport {
    step_count: u64,
    max_radial_drift: f64,
    quarter_period_position_errors: Vector2D,
    half_period_position_errors: Vector2D,
    end_position_errors: Vector2D,
}

impl std::fmt::Display for MeasurementReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "MeasurementReport {{ \nstep_count: {}\n max_radial_drift: {}\n quarter_period_position_errors: ({}, {})\n half_period_position_errors: ({}, {})\n end_position_errors: ({}, {}) \n}}",
            self.step_count,
            self.max_radial_drift,
            self.quarter_period_position_errors.x,
            self.quarter_period_position_errors.y,
            self.half_period_position_errors.x,
            self.half_period_position_errors.y,
            self.end_position_errors.x,
            self.end_position_errors.y
        )
    }
}
impl MeasurementReport {
    fn new(
        step_count: u64,
        max_radial_drift: f64,
        quarter_period_position_errors: Vector2D,
        half_period_position_errors: Vector2D,
        end_position_errors: Vector2D,
    ) -> Self {
        MeasurementReport {
            step_count,
            max_radial_drift,
            quarter_period_position_errors,
            half_period_position_errors,
            end_position_errors,
        }
    }
}

fn run_fixed_center_simulation(total_steps: u64) -> Result<Option<MeasurementReport>, ValueErrors> {
    let planet: Planet = Planet::new(Vector2D::new(1.0, 0.0), Vector2D::new(0.0, 1.0)).unwrap();
    let mut simulation = FixedCenterSimulation::new(planet, total_steps, 1.0);
    let mut max_radial_drift: f64 = 0.0;
    let mut quarter_period_position_errors: Vector2D = Vector2D::new(0.0, 0.0);
    let mut half_period_position_errors: Vector2D = Vector2D::new(0.0, 0.0);
    let mut end_position_errors: Vector2D = Vector2D::new(0.0, 0.0);

    for i in 0..total_steps {
        let step_result = simulation.step()?;
        match step_result {
            Some(output) => {
                max_radial_drift =
                    max_radial_drift.max((output.position.magnitude() - 1.0).abs());
                if i == total_steps / 4 - 1 {
                    quarter_period_position_errors = output.position.add(&Vector2D::new(0.0, -1.0));
                }
                if i == total_steps / 2 - 1 {
                    half_period_position_errors = output.position.add(&Vector2D::new(1.0, 0.0));
                }
                if i == total_steps - 1 {
                    end_position_errors = output.position.add(&Vector2D::new(-1.0, 0.0));
                }
            }
            None => {
                println!("Simulation complete at iteration {}", i);
                break;
            }
        }
    }

    Ok(Some(MeasurementReport::new(
        total_steps,
        max_radial_drift,
        quarter_period_position_errors,
        half_period_position_errors,
        end_position_errors,
    )))
}


fn main() {
    let report = run_fixed_center_simulation(240);
    if report.is_ok() {
        println!("240 steps: {}", report.unwrap().unwrap());
    } else {
        println!("240 steps: Simulation failed");
    }
    let report2 = run_fixed_center_simulation(480);
    if report2.is_ok() {
        println!("480 steps: {}", report2.unwrap().unwrap());
    } else {
        println!("480 steps: Simulation failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use simulation::simulation::FixedCenterOutput;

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
        assert!(matches!(simulation.step().unwrap(), None));
        assert!((latest_output.unwrap().position.x - 1.0).abs() < 0.01);
        assert!((latest_output.unwrap().position.y - 0.0).abs() < 0.01);
        assert!(max_radial_drift < 0.02);
    }
}
