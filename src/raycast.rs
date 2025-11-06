use raylib::prelude::*;
use crate::maze::Maze;
use crate::player::Player;
use crate::texture::TextureManager;

fn lerp(a: u8, b: u8, t: f32) -> u8 {
    ((a as f32) + (b as f32 - a as f32) * t).clamp(0.0, 255.0) as u8
}
fn fog_colorize(color: Color, fog: Color, t: f32) -> Color {
    Color::new(lerp(color.r, fog.r, t), lerp(color.g, fog.g, t), lerp(color.b, fog.b, t), color.a)
}

pub fn render_3d(
    d: &mut RaylibDrawHandle,
    maze: &Maze,
    player: &Player,
    screen_w: i32,
    screen_h: i32,
    block_size: i32,
    texman: &TextureManager,
) -> Vec<f32> {
    // Escala horizontal
    const RENDER_SCALE: f32 = 0.5;
    let rw = ((screen_w as f32) * RENDER_SCALE).max(1.0) as i32;
    let scale_x = ((screen_w as f32) / (rw as f32)).ceil() as i32;

    // Z-buffer
    let mut z_buffer = vec![f32::INFINITY; screen_w as usize];

    // Cielo y piso
    let sky   = Color::new(40, 52, 84, 255);
    let floor_color = Color::new(30, 26, 22, 255);
    d.draw_rectangle(0, 0, screen_w, screen_h / 2, sky);
    d.draw_rectangle(0, screen_h / 2, screen_w, screen_h - screen_h / 2, floor_color);

    // Dirección y plano
    let dir_x = player.a.cos();
    let dir_y = player.a.sin();
    let plane_scale = (player.fov * 0.5).tan();
    let plane_x = -player.a.sin() * plane_scale;
    let plane_y =  player.a.cos() * plane_scale;

    // Posición (en celdas)
    let pos_x = player.pos.x / block_size as f32;
    let pos_y = player.pos.y / block_size as f32;

    // Fog
    let fog_col = sky;
    let max_dist = 16.0_f32;

    for xs in 0..rw {
        // Columna
        let x0 = xs * scale_x;
        let x1 = (x0 + scale_x).min(screen_w);

        // Cámara normalizada
        let camera_x = (2.0 * xs as f32 / rw as f32) - 1.0;
        let ray_dir_x = dir_x + plane_x * camera_x;
        let ray_dir_y = dir_y + plane_y * camera_x;

        let mut map_x = pos_x.floor() as i32;
        let mut map_y = pos_y.floor() as i32;

        let delta_dist_x = if ray_dir_x.abs() < 1e-6 { f32::INFINITY } else { (1.0 / ray_dir_x).abs() };
        let delta_dist_y = if ray_dir_y.abs() < 1e-6 { f32::INFINITY } else { (1.0 / ray_dir_y).abs() };

        let (step_x, mut side_dist_x) = if ray_dir_x < 0.0 {
            (-1, (pos_x - map_x as f32) * delta_dist_x)
        } else { (1, ((map_x as f32 + 1.0) - pos_x) * delta_dist_x) };

        let (step_y, mut side_dist_y) = if ray_dir_y < 0.0 {
            (-1, (pos_y - map_y as f32) * delta_dist_y)
        } else { (1, ((map_y as f32 + 1.0) - pos_y) * delta_dist_y) };

        let mut hit = false;
        let mut side = 0;
        let mut hit_char = ' ';
        let max_steps = 32; // límite rendimiento
        for _ in 0..max_steps {
            if side_dist_x < side_dist_y {
                side_dist_x += delta_dist_x; map_x += step_x; side = 0;
            } else {
                side_dist_y += delta_dist_y; map_y += step_y; side = 1;
            }
            if map_x < 0 || map_y < 0 || map_x as usize >= maze.cols || map_y as usize >= maze.rows {
                break;
            }
            let ch = maze.grid[map_y as usize][map_x as usize];
            if ch != ' ' && ch != 'S' {
                hit = true; hit_char = ch; break;
            }
        }
        if !hit { continue; }

        // Distancia perpendicular
        let mut perp_dist = if side == 0 {
            (map_x as f32 - pos_x + (1 - step_x) as f32 * 0.5) / ray_dir_x
        } else {
            (map_y as f32 - pos_y + (1 - step_y) as f32 * 0.5) / ray_dir_y
        };
        perp_dist = perp_dist.abs().max(0.35);

        // Z-buffer
        for x in x0..x1 {
            if x >= 0 && x < screen_w {
                z_buffer[x as usize] = perp_dist;
            }
        }

        // Altura pared
        let line_height = ((screen_h as f32) / perp_dist).round() as i32;
        // Cap altura
        let line_height = line_height.clamp(1, screen_h * 3);

        let mut draw_start = (screen_h - line_height) / 2;
        let mut draw_end   = (screen_h + line_height) / 2;
        if draw_start < 0 { draw_start = 0; }
        if draw_end >= screen_h { draw_end = screen_h - 1; }

        // Coordenada textura X
        let wall_x_world = if side == 0 {
            pos_y + perp_dist * ray_dir_y
        } else {
            pos_x + perp_dist * ray_dir_x
        };
        let mut wall_x = wall_x_world - wall_x_world.floor();
        if (side == 0 && ray_dir_x > 0.0) || (side == 1 && ray_dir_y < 0.0) {
            wall_x = 1.0 - wall_x;
        }

        // Textura de la pared o puerta
        let tex = if hit_char == 'E' {
            texman.get_goal()
        } else {
            texman.get_wall(hit_char)
        };
        
        if let Some(tex) = tex {
            let tex_w = tex.w as f32;
            let tex_h = tex.h as f32;
            let tex_x = (wall_x * tex_w).floor().clamp(0.0, tex_w - 1.0) as i32;

            // Step proporción
            let step = tex_h / line_height.max(1) as f32;
            let mut tex_pos = ((draw_start - (screen_h - line_height) / 2) as f32) * step;

            let t = (perp_dist / max_dist).clamp(0.0, 1.0);

            for y in draw_start..=draw_end {
                let tex_y = (tex_pos.floor() as i32).clamp(0, tex.h - 1);
                tex_pos += step;

                let c = tex.sample_uv(
                    (tex_x as f32 + 0.5) / tex_w,
                    (tex_y as f32 + 0.5) / tex_h,
                );
                if c.a < 10 { continue; }

                let cf = fog_colorize(c, fog_col, t);

                // Upscale
                for x_real in x0..x1 {
                    d.draw_pixel(x_real, y, cf);
                }
            }
        } else {
            // Fallback color
            let t = (perp_dist / max_dist).clamp(0.0, 1.0);
            let base = Color::LIGHTGRAY;
            let cf = fog_colorize(base, fog_col, t);
            for x_real in x0..x1 {
                d.draw_line(x_real, draw_start, x_real, draw_end, cf);
            }
        }
    }

    z_buffer
}