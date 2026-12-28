#[cfg(test)]
mod tests;

#[derive(Clone, Copy)]
pub struct Vector2D {
    pub x: f64,
    pub y: f64,
}

impl Vector2D {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    pub fn magnitude(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
    pub fn scale(&self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s)
    }
    pub fn add(&self, v: &Vector2D) -> Self {
        Self::new(self.x + v.x, self.y + v.y)
    }
}
