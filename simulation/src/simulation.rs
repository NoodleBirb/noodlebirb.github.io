use std::fmt;

use crate::errordefs::ValueErrors;
use crate::planet::Planet;
use crate::vectors::Vector2D;

#[derive(Copy, Clone)]
pub struct FixedCenterOutput {
    pub position: Vector2D,
    pub velocity: Vector2D,
    pub acceleration: Vector2D,
    pub cur_time_elapsed: f64,
    pub cur_step: u64,
    pub total_steps: u64,
    pub radial_drift: f64,
}

impl fmt::Display for FixedCenterOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Step {}/{}: Position: ({}, {}), Velocity: ({}, {}), Acceleration: ({}, {}), Time Elapsed: {}, Radial Drift: {}",
            self.cur_step,
            self.total_steps,
            self.position.x,
            self.position.y,
            self.velocity.x,
            self.velocity.y,
            self.acceleration.x,
            self.acceleration.y,
            self.cur_time_elapsed,
            self.radial_drift
        )
    }
}
pub struct FixedCenterSimulation {
    planet: Planet,
    cur_step: u64,
    cur_time_elapsed: f64,
    total_steps: u64,
    dt: f64,
    starting_radius: f64,
}

impl FixedCenterSimulation {
    pub fn new(planet: Planet, total_steps: u64, orbit_target: f64) -> Self {
        Self {
            starting_radius: planet.radius(),
            planet,
            cur_step: 0,
            cur_time_elapsed: 0.0,
            total_steps,
            dt: 2.0 * std::f64::consts::PI * orbit_target / total_steps as f64, // currently assumes g = 1.0 and mass = 1.0, so orbital period is 2pi
        }
    }

    pub fn step(&mut self) -> Result<Option<FixedCenterOutput>, ValueErrors> {
        if self.cur_step >= self.total_steps {
            return Ok(None); // Simulation complete, no more steps to take
        }
        self.planet.advance_then_update(self.dt)?;
        self.cur_step += 1;
        self.cur_time_elapsed += self.dt;
        let radial_drift = (self.planet.radius() - self.starting_radius).abs();

        let cur_output = Some(FixedCenterOutput {
            position: self.planet.position(),
            velocity: self.planet.velocity(),
            acceleration: self.planet.acceleration(),
            cur_time_elapsed: self.cur_time_elapsed,
            cur_step: self.cur_step,
            total_steps: self.total_steps,
            radial_drift,
        });

        Ok(cur_output)
    }

    pub fn planet(&self) -> &Planet {
        &self.planet
    }
}
