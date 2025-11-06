// src/win.rs
use raylib::prelude::*;

/// Dibuja la pantalla de éxito.
/// `time_sec`: tiempo total de nivel (segundos).
pub fn draw_win(d: &mut RaylibDrawHandle, w: i32, h: i32, time_sec: f32) {
    let bg = Color::new(24, 38, 32, 255);
    d.clear_background(bg);

    let title = "¡Nivel completado!";
    let subt  = &format!("Tiempo: {:.2} s", time_sec);
    let prompt = "ENTER/Click: Menú   |   R: Reintentar";

    let title_size = 56;
    let subt_size = 28;
    let prompt_size = 22;

    let tw = d.measure_text(title, title_size);
    let sw = d.measure_text(subt, subt_size);
    let pw = d.measure_text(prompt, prompt_size);

    let cx = w / 2;
    let cy = h / 2;

    d.draw_text(title, cx - tw/2, cy - 80, title_size, Color::GOLD);
    d.draw_text(subt,  cx - sw/2, cy - 24, subt_size, Color::RAYWHITE);
    d.draw_rectangle(cx - 160, cy + 8, 320, 2, Color::DARKGREEN);
    d.draw_text(prompt, cx - pw/2, cy + 24, prompt_size, Color::LIGHTGRAY);
}
