use crate::errordefs::ValueErrors::{self, NonFiniteValue};
use crate::vectors::Vector2D;

#[cfg(test)]
mod tests;

const GRAVITATIONAL_CONSTANT: f64 = 1.0;
pub struct Planet {
    position: Vector2D,
    velocity: Vector2D,
    acceleration: Vector2D,
}

impl Planet {
    pub fn new(position: Vector2D, velocity: Vector2D) -> Result<Self, ValueErrors> {
        let mut temp: Planet = Self {
            position,
            velocity,
            acceleration: Vector2D::new(0.0, 0.0),
        };
        match temp.update_gravitational_acceleration() {
            Ok(_) => {}
            Err(ValueErrors::NonFiniteValue) => {
                // planet is invalid if initial position is non-finite, return error
                return Err(NonFiniteValue);
            }
            Err(_) => {
                // planet is valid even if initial position is zero, just keep acceleration as zero
            }
        }
        Ok(temp)
    }
    pub fn from_components(
        x_pos: f64,
        y_pos: f64,
        x_vel: f64,
        y_vel: f64,
    ) -> Result<Self, ValueErrors> {
        Self::new(
            Vector2D { x: x_pos, y: y_pos },
            Vector2D { x: x_vel, y: y_vel },
        )
    }
    pub fn radius(&self) -> f64 {
        self.position.magnitude()
    }
    pub fn position(&self) -> Vector2D {
        self.position
    }
    pub fn velocity(&self) -> Vector2D {
        self.velocity
    }
    pub fn acceleration(&self) -> Vector2D {
        self.acceleration
    }
    pub(crate) fn displace(&mut self, dt: f64) {
        self.position = self.position.add(&self.velocity.scale(dt));
    }
    pub(crate) fn accelerate(&mut self, dt: f64) {
        self.velocity = self.velocity.add(&self.acceleration.scale(dt));
    }
    pub(crate) fn advance(&mut self, dt: f64) {
        self.accelerate(dt);
        self.displace(dt);
    }
    pub fn advance_then_update(&mut self, dt: f64) -> Result<(), ValueErrors> {
        let cur_pos: Vector2D = self.position;
        let cur_vel: Vector2D = self.velocity;
        self.advance(dt);
        match self.update_gravitational_acceleration() {
            Ok(_) => {}
            Err(e) => {
                // If updating acceleration fails, revert position and velocity to previous state
                self.position = cur_pos;
                self.velocity = cur_vel;
                return Err(e);
            }
        }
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
    pub(crate) fn update_gravitational_acceleration(&mut self) -> Result<(), ValueErrors> {
        let force_scalar = self.get_force_scalar()?;
        self.acceleration = self.position.scale(force_scalar);
        Ok(())
    }
}
