use std::collections::HashMap;
use raylib::prelude::*;

/// Textura CPU para raycaster
#[derive(Clone)]
pub struct CpuTexture {
    pub w: i32,
    pub h: i32,
    pub data: Vec<Color>,
}

impl CpuTexture {
    pub fn sample_uv(&self, u: f32, v: f32) -> Color {
        let mut uu = u.fract();
        let mut vv = v.fract();
        if uu < 0.0 { uu += 1.0; }
        if vv < 0.0 { vv += 1.0; }
        let x = ((uu * self.w as f32) as i32).clamp(0, self.w - 1);
        let y = ((vv * self.h as f32) as i32).clamp(0, self.h - 1);
        let idx = (y * self.w + x) as usize;
        if idx < self.data.len() {
            self.data[idx]
        } else {
            Color::MAGENTA // error
        }
    }
}

pub struct TextureManager {
    pub walls: HashMap<char, CpuTexture>,
    pub goal: Option<CpuTexture>, // puerta/meta
    pub enemy: Option<CpuTexture>, // sprites enemigos
}

impl TextureManager {
    pub fn new() -> Self {
        Self {
            walls: HashMap::new(),
            goal: None,
            enemy: None,
        }
    }

    pub fn load_wall(&mut self, _rl: &RaylibHandle, key: char, path: &str) -> Result<(), String> {
        let img = Image::load_image(path).map_err(|e| format!("No pude cargar {}: {:?}", path, e))?;
        let w = img.width();
        let h = img.height();
        let data = img.get_image_data().to_vec();
        if data.len() != (w * h) as usize {
            return Err("Dimensiones inválidas".into());
        }
        self.walls.insert(key, CpuTexture { w, h, data });
        Ok(())
    }

    pub fn load_goal(&mut self, _rl: &RaylibHandle, path: &str) -> Result<(), String> {
        let img = Image::load_image(path).map_err(|e| format!("No pude cargar {}: {:?}", path, e))?;
        let w = img.width();
        let h = img.height();
        let data = img.get_image_data().to_vec();
        self.goal = Some(CpuTexture { w, h, data });
        Ok(())
    }

    pub fn get_wall(&self, key: char) -> Option<&CpuTexture> {
        self.walls.get(&key)
    }

    pub fn get_goal(&self) -> Option<&CpuTexture> {
        self.goal.as_ref()
    }

    pub fn load_enemy(&mut self, _rl: &RaylibHandle, path: &str) -> Result<(), String> {
        let img = Image::load_image(path).map_err(|e| format!("No pude cargar {}: {:?}", path, e))?;
        let w = img.width();
        let h = img.height();
        let data = img.get_image_data().to_vec();
        self.enemy = Some(CpuTexture { w, h, data });
        Ok(())
    }

    pub fn get_enemy(&self) -> Option<&CpuTexture> {
        self.enemy.as_ref()
    }
}

