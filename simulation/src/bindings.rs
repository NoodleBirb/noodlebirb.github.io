use wasm_bindgen::prelude::*;
use crate::simulation::{FixedCenterOutput, FixedCenterSimulation};
use crate::planet::Planet;
use crate::vectors::Vector2D;

#[wasm_bindgen]
pub struct FixedCenterOutputWasm {
    output: FixedCenterOutput,
}

impl FixedCenterOutputWasm {
    pub fn new(output: FixedCenterOutput) -> Self {
        Self { output }
    }
}

#[wasm_bindgen]
impl FixedCenterOutputWasm {

    #[wasm_bindgen(getter)]
    pub fn position_x(&self) -> f64 {
        self.output.position.x
    }

    #[wasm_bindgen(getter)]
    pub fn position_y(&self) -> f64 {
        self.output.position.y
    }
}


#[wasm_bindgen]
pub struct FixedCenterSimulationWasm {
    simulation: crate::simulation::FixedCenterSimulation,
}

#[wasm_bindgen]
impl FixedCenterSimulationWasm {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let planet = Planet::new(Vector2D::new(1.0, 0.0), Vector2D::new(0.0, 1.0)).unwrap();
        Self { simulation: FixedCenterSimulation::new(planet, 240, 1.0) }
    }

    #[wasm_bindgen]
    pub fn step(&mut self)
    -> Result<Option<FixedCenterOutputWasm>, JsValue>
    {
        match self.simulation.step() {
            Ok(Some(output)) => Ok(Some(FixedCenterOutputWasm::new(output))),
            Ok(None) => Ok(None),
            Err(e) => Err(JsValue::from_str(&format!("Simulation error: {:?}", e))),
        }
    }
}



