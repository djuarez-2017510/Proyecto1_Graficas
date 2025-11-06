// src/sprites.rs
use raylib::prelude::*;
use crate::player::Player;

/// Sprite simple en el mundo 2D (coordenadas en píxeles del mundo).
#[derive(Debug, Clone, Copy)]
pub struct Enemy {
    pub pos: Vector2,
    pub base_color: Color,
    pub collision_radius: f32,
}

impl Enemy {
    pub fn new(x: f32, y: f32, color: Color) -> Self {
        Self { 
            pos: Vector2::new(x, y), 
            base_color: color,
            collision_radius: 20.0, // Radio de colisión en píxeles
        }
    }

    /// Distancia al jugador (en píxeles del mundo).
    pub fn dist_to(&self, p: &Player) -> f32 {
        let dx = self.pos.x - p.pos.x;
        let dy = self.pos.y - p.pos.y;
        (dx*dx + dy*dy).sqrt()
    }

    /// Verifica si el jugador está colisionando con este sprite
    pub fn is_colliding_with(&self, player: &Player) -> bool {
        self.dist_to(player) < self.collision_radius
    }
}

/// Dibuja sprites con oclusión por z-buffer
/// Usa textura si está disponible, sino color sólido con animación.
pub fn draw_sprites(
    d: &mut RaylibDrawHandle,
    enemies: &mut [Enemy],
    player: &Player,
    z_buffer: &[f32],
    screen_w: i32,
    screen_h: i32,
    block_size: i32,
    time_sec: f32,
    texman: &crate::texture::TextureManager,
) {
    // Ordenar de lejos a cerca
    enemies.sort_by(|a, b| b.dist_to(player).partial_cmp(&a.dist_to(player)).unwrap());

    let w = screen_w as f32;
    let h = screen_h as f32;

    // Parámetros de cámara (dirección + plano)
    let dir_x = player.a.cos();
    let dir_y = player.a.sin();
    let plane_scale = (player.fov * 0.5).tan();
    let plane_x = -player.a.sin() * plane_scale;
    let plane_y =  player.a.cos() * plane_scale;

    for e in enemies.iter() {
        // Vector desde el jugador al sprite (en celdas del mundo)
        let rel_x = (e.pos.x - player.pos.x) / block_size as f32;
        let rel_y = (e.pos.y - player.pos.y) / block_size as f32;

        // Transformación a espacio de cámara (matriz inversa [dir plane])
        let inv_det = 1.0 / (plane_x * dir_y - dir_x * plane_y); // 1/(plane·perp(dir))
        let trans_x = inv_det * ( dir_y * rel_x - dir_x * rel_y); // coordenada x
        let trans_y = inv_det * (-plane_y * rel_x + plane_x * rel_y); // profundidad (>0 delante)

        if trans_y <= 1e-3 { continue; } // detrás del jugador

        // Proyección a pantalla
        let sprite_screen_x = ((w / 2.0) * (1.0 + trans_x / trans_y)).round();

        // Tamaño del sprite en píxeles (ajusta el factor para gusto)
        let sprite_size = (h / trans_y) * 0.55;
        if sprite_size < 1.0 { continue; }

        // Caja de dibujo en pantalla
        let half = sprite_size * 0.5;
        let mut start_x = (sprite_screen_x - half).floor() as i32;
        let mut end_x   = (sprite_screen_x + half).ceil()  as i32;
        let eye = h * 0.5;
        let mut start_y = (eye - half).floor() as i32;
        let mut end_y   = (eye + half).ceil()  as i32;

        if end_x < 0 || start_x >= screen_w { continue; }
        if end_y < 0 || start_y >= screen_h { continue; }

        start_x = start_x.clamp(0, screen_w - 1);
        end_x   = end_x.clamp(0, screen_w - 1);
        start_y = start_y.clamp(0, screen_h - 1);
        end_y   = end_y.clamp(0, screen_h - 1);

        // Animación simple: parpadeo/“fuego” con seno del tiempo
        let pulse = (time_sec * 6.0).sin().abs(); // 0..1
        let anim_color = Color::new(
            ((e.base_color.r as f32 * (0.7 + 0.3 * pulse)) as u8).min(255),
            ((e.base_color.g as f32 * (0.7 + 0.3 * pulse)) as u8).min(255),
            ((e.base_color.b as f32 * (0.7 + 0.3 * pulse)) as u8).min(255),
            255,
        );

        // Dibujo con oclusión
        if let Some(enemy_tex) = texman.get_enemy() {
            // Renderizar con textura
            let sprite_w = (end_x - start_x + 1) as f32;
            let sprite_h = (end_y - start_y + 1) as f32;
            
            for x in start_x..=end_x {
                let col = x as usize;
                if col < z_buffer.len() && trans_y >= z_buffer[col] { continue; }
                
                // Coordenada U (horizontal) en la textura
                let u = (x - start_x) as f32 / sprite_w.max(1.0);
                
                for y in start_y..=end_y {
                    // Coordenada V (vertical) en la textura
                    let v = (y - start_y) as f32 / sprite_h.max(1.0);
                    
                    // Obtener color de la textura
                    let mut color = enemy_tex.sample_uv(u, v);
                    
                    // Aplicar animación de pulso
                    let pulse = (time_sec * 6.0).sin().abs();
                    color.r = ((color.r as f32 * (0.8 + 0.2 * pulse)) as u8).min(255);
                    color.g = ((color.g as f32 * (0.8 + 0.2 * pulse)) as u8).min(255);
                    color.b = ((color.b as f32 * (0.8 + 0.2 * pulse)) as u8).min(255);
                    
                    // Skip píxeles transparentes
                    if color.a > 10 {
                        d.draw_pixel(x, y, color);
                    }
                }
            }
        } else {
            // Fallback: renderizar con color sólido como antes
            for x in start_x..=end_x {
                let col = x as usize;
                if col < z_buffer.len() && trans_y >= z_buffer[col] { continue; }
                d.draw_line(x, start_y, x, end_y, anim_color);
            }
        }
    }
}

/// Verifica colisiones del jugador con todos los sprites y aplica daño
pub fn check_sprite_collisions(enemies: &[Enemy], player: &mut Player) -> bool {
    for enemy in enemies {
        if enemy.is_colliding_with(player) {
            player.take_damage(10.0); // 10 puntos de daño por colisión
            return true; // Hay colisión
        }
    }
    false // No hay colisión
}
