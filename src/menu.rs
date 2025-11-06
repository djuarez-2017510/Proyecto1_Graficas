use raylib::prelude::*;

/// Dibuja la pantalla de bienvenida con selector de niveles.
/// `levels`: lista de nombres a mostrar (por ejemplo: ["level1.txt", "level2.txt"]).
/// `selected`: índice del nivel seleccionado.
pub fn draw_menu_levels(
    d: &mut RaylibDrawHandle,
    w: i32,
    h: i32,
    time_sec: f32,
    levels: &[String],
    selected: usize,
) {
    // Fondo animado sutil
    let t = (time_sec * 0.5).sin() * 0.5 + 0.5;
    let bg = Color::new(
        (30.0 + 22.0 * t) as u8,
        (34.0 + 18.0 * t) as u8,
        (46.0 + 36.0 * t) as u8,
        255,
    );
    d.clear_background(bg);

    // Títulos
    let title = "Maze_Danjua";
    let subtitle = "Selecciona un nivel";
    let title_size = 58;
    let sub_size = 26;
    let tw = d.measure_text(title, title_size);
    let sw = d.measure_text(subtitle, sub_size);
    let cx = w / 2;

    let y_offset = (time_sec * 2.0).sin() * 6.0;
    d.draw_text(title, cx - tw/2, (h/5) + y_offset as i32, title_size, Color::WHITE);
    d.draw_text(subtitle, cx - sw/2, (h/5) + 60 + y_offset as i32, sub_size, Color::LIGHTGRAY);

    // Lista de niveles
    let base_y = h/2 - 20;
    let line_h = 32;
    for (i, name) in levels.iter().enumerate() {
        let label = format!("{} {}", if i == selected { "▶" } else { " " }, name);
        let size = if i == selected { 26 } else { 22 };
        let col  = if i == selected { Color::GOLD } else { Color::RAYWHITE };
        let wtxt = d.measure_text(&label, size);
        d.draw_text(&label, cx - wtxt/2, base_y + (i as i32 - 1) * line_h, size, col);
    }

    // Instrucciones
    let help1 = "↑/↓ o W/S: Mover selección    ENTER / Click: Iniciar    ESC: Salir";
    let help2 = "En juego: Mouse mira | WASD mueve | ESC alterna cursor | F1 vuelve al menú";
    let h1w = d.measure_text(help1, 18);
    let h2w = d.measure_text(help2, 18);
    d.draw_text(help1, cx - h1w/2, h - 64, 18, Color::GRAY);
    d.draw_text(help2, cx - h2w/2, h - 40, 18, Color::GRAY);

    // Créditos
    d.draw_text("by danjua", 16, h - 28, 18, Color::RAYWHITE);
}
