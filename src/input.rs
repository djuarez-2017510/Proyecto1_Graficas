use raylib::prelude::*;
use crate::player::Player;
use crate::maze::Maze;

pub fn process_input(
    window: &RaylibHandle,
    player: &mut Player,
    maze: &Maze,
    block: i32,
    dt: f32,
) {
    use std::f32::consts::PI;

    // Rotación con mouse
    // Sensibilidad: ajusta a tu gusto (radianes por pixel).
    const MOUSE_SENS: f32 = 0.0023;
    let md = window.get_mouse_delta(); // movimiento del mouse desde el frame anterior
    player.a += md.x * MOUSE_SENS;

    // Normaliza ángulo
    if player.a > PI { player.a -= 2.0 * PI; }
    if player.a < -PI { player.a += 2.0 * PI; }

    // Rotación con flechas
    const ROT_SPEED: f32 = PI / 2.5; // rad/s
    if window.is_key_down(KeyboardKey::KEY_LEFT)  { player.a -= ROT_SPEED * dt; }
    if window.is_key_down(KeyboardKey::KEY_RIGHT) { player.a += ROT_SPEED * dt; }

    // Movimiento con colisiones
    let mut dx = 0.0f32;
    let mut dy = 0.0f32;

    let dir = Vector2::new(player.a.cos(), player.a.sin());
    let right = Vector2::new(-player.a.sin(), player.a.cos());

    if window.is_key_down(KeyboardKey::KEY_UP)    || window.is_key_down(KeyboardKey::KEY_W) { dx += dir.x; dy += dir.y; }
    if window.is_key_down(KeyboardKey::KEY_DOWN)  || window.is_key_down(KeyboardKey::KEY_S) { dx -= dir.x; dy -= dir.y; }
    if window.is_key_down(KeyboardKey::KEY_A) { dx -= right.x; dy -= right.y; }
    if window.is_key_down(KeyboardKey::KEY_D) { dx += right.x; dy += right.y; }

    if dx != 0.0 || dy != 0.0 {
        let len = (dx*dx + dy*dy).sqrt();
        if len > 0.0 {
            dx /= len; dy /= len; // normaliza
        }
        let step = player.speed * dt;
        let new_x = player.pos.x + dx * step;
        let new_y = player.pos.y + dy * step;

        let bx = block as f32;
        let next_col = (new_x / bx).floor() as isize;
        let next_row = (new_y / bx).floor() as isize;

        // permite deslizamiento en eje libre
        let cur_col = (player.pos.x / bx).floor() as isize;
        let cur_row = (player.pos.y / bx).floor() as isize;

        if !maze.is_solid(cur_row, next_col) { player.pos.x = new_x; }
        if !maze.is_solid(next_row, cur_col) { player.pos.y = new_y; }
    }
}
