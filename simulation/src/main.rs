struct Planet {
    x: f64,
    y: f64,
}

impl Planet {
    fn radius(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
    fn displace(&mut self, x_change: f64, y_change: f64) {
        self.x += x_change;
        self.y += y_change;
    }
}

fn main() {
    let mut foo_planet: Planet = Planet { x: 3.0, y: 4.0 };

    println!("The radius of foo_planet is {}", foo_planet.radius());
    foo_planet.displace(1.0, 1.0);
    println!("The new radius of foo_planet is {}", foo_planet.radius());
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radius_test() {
        let mut rad_planet: Planet = Planet { x: 3.0, y: 4.0 };
        assert!((rad_planet.radius() - 5.0).abs() < 1e-10);
    }
    #[test]
    fn radius_ownership_test() {
        let mut rad_planet: Planet = Planet { x: 3.0, y: 4.0 };
        rad_planet.radius();
        rad_planet.radius(); // should not throw an error
    }
    #[test]
    fn displacement_test() {
        let mut dis_planet: Planet = Planet { x: 3.0, y: 4.0 };
        dis_planet.displace(1.0, 1.0);
        assert!((dis_planet.x - 4.0).abs() < 1e-10);
        assert!((dis_planet.y - 5.0).abs() < 1e-10);
    }
}