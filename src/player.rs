use raylib::prelude::*;


#[derive(Debug, Clone, Copy)]
pub struct Player {
pub pos: Vector2, // posición en píxeles
pub a: f32, // ángulo (rad)
pub fov: f32, // campo de visión (rad)
pub speed: f32, // pix/seg aprox (ajustado por dt simple)
pub health: f32, // vida (0-100)
pub max_health: f32, // vida máxima
}


impl Player {
    pub fn new(x: f32, y: f32) -> Self {
        Self { 
            pos: Vector2::new(x, y), 
            a: 0.0, 
            fov: std::f32::consts::FRAC_PI_4, 
            speed: 150.0,
            health: 100.0,
            max_health: 100.0,
        }
    }

    pub fn take_damage(&mut self, damage: f32) {
        self.health = (self.health - damage).max(0.0);
    }

    pub fn is_alive(&self) -> bool {
        self.health > 0.0
    }


}