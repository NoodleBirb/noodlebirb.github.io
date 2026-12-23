
struct Planet {
    x: f64,
    y: f64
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
    let mut foo_planet = Planet{
        x: 3.0, 
        y: 4.0,
    };

    println!("The radius of foo_planet is {}", foo_planet.radius());
    foo_planet.displace(1.0, 1.0);
    println!("The new radius of foo_planet is {}", foo_planet.radius());
}
