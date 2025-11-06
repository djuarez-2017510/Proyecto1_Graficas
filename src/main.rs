use raylib::prelude::*;
use std::time::Instant;
use std::path::Path;

mod maze;
mod player;
mod input;
mod minimap;
mod raycast;
mod sprites;
mod menu;
mod win;
mod texture;

use maze::Maze;
use player::Player;
use input::process_input;
use minimap::draw_minimap;
use raycast::render_3d;
use sprites::{Enemy, draw_sprites};
use menu::draw_menu_levels;
use win::draw_win;
use texture::TextureManager;

const WIN_W: i32 = 800;
const WIN_H: i32 = 600;
const BLOCK_SIZE: i32 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GameState { Menu, Playing, Win }

fn find_char_center_px(maze: &Maze, ch: char) -> Option<Vector2> {
    for (r, row) in maze.grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == ch {
                let x = (c as i32 * BLOCK_SIZE + BLOCK_SIZE / 2) as f32;
                let y = (r as i32 * BLOCK_SIZE + BLOCK_SIZE / 2) as f32;
                return Some(Vector2::new(x, y));
            }
        }
    }
    None
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIN_W, WIN_H)
        .title("Maze_Danjua — Texturas")
        .build();

    rl.set_target_fps(120);

    // Estado inicial
    rl.show_cursor();
    rl.enable_cursor();

    // Lista de niveles
    let levels: Vec<String> = vec![
        "Nivel 1".to_string(),
        "Nivel 2".to_string(), 
        "Nivel 3".to_string(),
    ];
    
    let level_files: Vec<String> = vec![
        "assets/level1.txt".to_string(),
        "assets/level2.txt".to_string(),
        "assets/level3.txt".to_string(),
    ];
    let mut selected_idx: usize = 0;

    // Mundo
    let mut maze = Maze::load_from_file(&level_files[0]);
    let mut goal_px = find_char_center_px(&maze, 'E')
        .unwrap_or(Vector2::new((BLOCK_SIZE*10) as f32, (BLOCK_SIZE*10) as f32));

    // Jugador
    let default_spawn = Vector2::new((BLOCK_SIZE * 2) as f32 + 20.0, (BLOCK_SIZE * 2) as f32 + 20.0);
    let mut player = Player::new(default_spawn.x, default_spawn.y);

    // Sprites enemigos
    let mut enemies = vec![
        Enemy::new((BLOCK_SIZE * 5)  as f32 + 20.0, (BLOCK_SIZE * 3)  as f32 + 20.0, Color::ORANGE),
        Enemy::new((BLOCK_SIZE * 8)  as f32 + 32.0, (BLOCK_SIZE * 6)  as f32 + 18.0, Color::YELLOW),
        Enemy::new((BLOCK_SIZE * 10) as f32 + 10.0, (BLOCK_SIZE * 9)  as f32 + 40.0, Color::PINK),
    ];

    // Gestor de texturas
    let mut texman = TextureManager::new();

    // Texturas de paredes por nivel
    let _ = texman.load_wall(&rl, '#', "assets/textures/wall1.jpg");
    let _ = texman.load_wall(&rl, 'A', "assets/textures/wall2.jpg");
    let _ = texman.load_wall(&rl, 'B', "assets/textures/wall2.jpg");
    let _ = texman.load_wall(&rl, 'C', "assets/textures/wall3.jpg");
    
    // Texturas de puerta y enemigo
    let _ = texman.load_goal(&rl, "assets/textures/puerta.png");
    let _ = texman.load_enemy(&rl, "assets/textures/enemy.png")
        .or_else(|_| texman.load_enemy(&rl, "assets/textures/enemy.jpg"));

    let mut game_state = GameState::Menu;
    let mut last = Instant::now();
    let mut fps_avg: f32 = 60.0;

    let mut level_start_time = Instant::now();
    let mut level_finish_time: Option<Instant> = None;

    while !rl.window_should_close() {
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().max(1.0 / 500.0);
        last = now;
        let time_sec = now.duration_since(level_start_time).as_secs_f32();

        match game_state {
            GameState::Menu => {
                // INPUT menú
                let mut start_pressed = false;

                if rl.is_key_pressed(KeyboardKey::KEY_DOWN) || rl.is_key_pressed(KeyboardKey::KEY_S) {
                    selected_idx = (selected_idx + 1).min(levels.len() - 1);
                }
                if rl.is_key_pressed(KeyboardKey::KEY_UP) || rl.is_key_pressed(KeyboardKey::KEY_W) {
                    if selected_idx > 0 { selected_idx -= 1; }
                }
                if rl.is_key_pressed(KeyboardKey::KEY_ENTER)
                    || rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
                    start_pressed = true;
                }

                // DIBUJO menú
                {
                    let mut d = rl.begin_drawing(&thread);
                    draw_menu_levels(&mut d, WIN_W, WIN_H, time_sec, &levels, selected_idx);
                }

                if start_pressed {
                    maze = Maze::load_from_file(&level_files[selected_idx]);
                    goal_px = find_char_center_px(&maze, 'E')
                        .unwrap_or(Vector2::new((BLOCK_SIZE*10) as f32, (BLOCK_SIZE*10) as f32));
                    let spawn = find_char_center_px(&maze, 'S').unwrap_or(default_spawn);
                    player.pos = spawn;
                    player.a = 0.0;

                    rl.hide_cursor();
                    rl.disable_cursor();

                    level_start_time = Instant::now();
                    level_finish_time = None;

                    game_state = GameState::Playing;
                }
                continue;
            }

            GameState::Playing => {
                // Cursor con ESC
                if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
                    if rl.is_cursor_hidden() { rl.show_cursor(); rl.enable_cursor(); }
                    else { rl.hide_cursor(); rl.disable_cursor(); }
                }

                // Movimiento
                process_input(&rl, &mut player, &maze, BLOCK_SIZE, dt);

                // Victoria
                let dx = player.pos.x - goal_px.x;
                let dy = player.pos.y - goal_px.y;
                let dist = (dx*dx + dy*dy).sqrt();
                let win_radius = (BLOCK_SIZE as f32) * 0.45;
                if dist <= win_radius {
                    game_state = GameState::Win;
                    level_finish_time = Some(Instant::now());
                    rl.show_cursor();
                    rl.enable_cursor();
                }

                // Renderizado
                {
                    let mut d = rl.begin_drawing(&thread);
                    d.clear_background(Color::new(20, 22, 28, 255));

                    // Raycasting
                    let zbuf = render_3d(&mut d, &maze, &player, WIN_W, WIN_H, BLOCK_SIZE, &texman);

                    // Colisiones sprites
                    use crate::sprites::check_sprite_collisions;
                    let _hit_sprite = check_sprite_collisions(&enemies, &mut player);
                    
                    // Sprites
                    draw_sprites(&mut d, &mut enemies, &player, &zbuf, WIN_W, WIN_H, BLOCK_SIZE, time_sec, &texman);

                    // HUD vida
                    let health_bar_w = 200;
                    let health_bar_h = 20;
                    let health_x = 10;
                    let health_y = 10;
                    
                    // Fondo de la barra de vida
                    d.draw_rectangle(health_x, health_y, health_bar_w, health_bar_h, Color::DARKGRAY);
                    
                    // Barra de vida (verde/amarillo/rojo según la vida)
                    let health_percent = player.health / player.max_health;
                    let current_health_w = (health_bar_w as f32 * health_percent) as i32;
                    let health_color = if health_percent > 0.6 {
                        Color::LIME
                    } else if health_percent > 0.3 {
                        Color::YELLOW
                    } else {
                        Color::RED
                    };
                    d.draw_rectangle(health_x, health_y, current_health_w, health_bar_h, health_color);
                    
                    // Texto de vida
                    d.draw_text(&format!("Vida: {:.0}/{:.0}", player.health, player.max_health), 
                               health_x, health_y + health_bar_h + 5, 18, Color::WHITE);

                    // FPS
                    fps_avg = fps_avg * 0.9 + (1.0 / dt) * 0.1;
                    d.draw_text(&format!("FPS: {:>5.1}", fps_avg), 10, WIN_H - 24, 20, Color::LIME);
                    d.draw_text("Mouse: mira | WASD: mover | ESC: cursor | F1: menú", 10, WIN_H - 48, 18, Color::GRAY);

                    // Minimapa
                    draw_minimap(&mut d, &maze, &player, BLOCK_SIZE, 0.2);
                    
                    // Mensaje muerte
                    if !player.is_alive() {
                        d.draw_rectangle(0, 0, WIN_W, WIN_H, Color::new(0, 0, 0, 150));
                        d.draw_text("¡HAS MUERTO!", WIN_W / 2 - 100, WIN_H / 2 - 50, 40, Color::RED);
                        d.draw_text("Presiona R para reiniciar", WIN_W / 2 - 120, WIN_H / 2, 20, Color::WHITE);
                        d.draw_text("Presiona F1 para el menú", WIN_W / 2 - 120, WIN_H / 2 + 30, 20, Color::WHITE);
                    }
                }

                // Reiniciar con R
                if !player.is_alive() && rl.is_key_pressed(KeyboardKey::KEY_R) {
                    let default_spawn = Vector2::new((BLOCK_SIZE * 2) as f32 + 20.0, (BLOCK_SIZE * 2) as f32 + 20.0);
                    player = Player::new(default_spawn.x, default_spawn.y);
                    level_start_time = Instant::now();
                    level_finish_time = None;
                }

                // Menú con F1
                if rl.is_key_pressed(KeyboardKey::KEY_F1) {
                    game_state = GameState::Menu;
                    rl.show_cursor();
                    rl.enable_cursor();
                }
            }

            GameState::Win => {
                // INPUT win screen
                let to_menu =
                    rl.is_key_pressed(KeyboardKey::KEY_ENTER) ||
                    rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
                let retry = rl.is_key_pressed(KeyboardKey::KEY_R);

                // Tiempo total del nivel
                let elapsed_sec = level_finish_time
                    .map(|f| f.duration_since(level_start_time).as_secs_f32())
                    .unwrap_or(0.0);

                // DIBUJO win screen
                {
                    let mut d = rl.begin_drawing(&thread);
                    draw_win(&mut d, WIN_W, WIN_H, elapsed_sec);
                }

                if to_menu {
                    game_state = GameState::Menu;
                } else if retry {
                    let spawn = find_char_center_px(&maze, 'S').unwrap_or(default_spawn);
                    player.pos = spawn;
                    player.a = 0.0;

                    rl.hide_cursor();
                    rl.disable_cursor();
                    level_start_time = Instant::now();
                    level_finish_time = None;

                    game_state = GameState::Playing;
                }
            }
        }
    }
}
