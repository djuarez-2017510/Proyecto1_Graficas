use raylib::prelude::*;
use crate::maze::Maze;
use crate::player::Player;

pub fn draw_minimap(
    d: &mut RaylibDrawHandle,
    maze: &Maze,
    player: &Player,
    block: i32,
    scale: f32,
) {
    let cell = (block as f32 * scale) as i32;
    let pad = 12;

    let map_w = maze.cols as i32 * cell;
    let map_h = maze.rows as i32 * cell;

    // Esquina superior derecha
    let start_x = d.get_screen_width() - map_w - pad;
    let start_y = pad;

    // Fondo semitransparente + borde (alpha 128 ≈ 0.5)
    d.draw_rectangle(start_x - 6, start_y - 6, map_w + 12, map_h + 12, Color::new(0, 0, 0, 128));
    d.draw_rectangle_lines(start_x - 6, start_y - 6, map_w + 12, map_h + 12, Color::GRAY);

    // SOLO paredes y marcadores (no pintes espacios)
    for r in 0..maze.rows {
        for c in 0..maze.cols {
            let ch = maze.grid[r][c];
            if ch == ' ' { continue; }

            let color = match ch {
                '#' => Color::DARKGRAY,
                'A' => Color::BROWN,
                'B' => Color::DARKBLUE,
                'C' => Color::DARKPURPLE,
                'D' => Color::DARKGREEN,
                'E' => Color::GREEN, // meta
                'S' => Color::BLUE,  // spawn
                _   => Color::GRAY,
            };

            let x = start_x + c as i32 * cell;
            let y = start_y + r as i32 * cell;
            d.draw_rectangle(x, y, cell, cell, color);
        }
    }

    // Jugador
    let px = start_x as f32 + (player.pos.x / block as f32) * cell as f32;
    let py = start_y as f32 + (player.pos.y / block as f32) * cell as f32;
    d.draw_circle(px as i32, py as i32, (cell as f32 * 0.25).max(2.0), Color::RED);

    // Dirección
    let dir_len = cell as f32 * 0.7;
    let dx = player.a.cos() * dir_len;
    let dy = player.a.sin() * dir_len;
    d.draw_line(px as i32, py as i32, (px + dx) as i32, (py + dy) as i32, Color::MAROON);
}
