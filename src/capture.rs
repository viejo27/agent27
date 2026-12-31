//! Captura de verificación: renderiza la pantalla con `TestBackend` y la vuelve
//! SVG (cada celda → rect de fondo + glifo) para inspeccionar en los tamaños de
//! envío. No es el backend de producción; es el banco de pruebas visual.

use crate::app::App;
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use ratatui::{Frame, Terminal};

const CELL_W: u16 = 8;
const CELL_H: u16 = 16;

/// Paleta xterm-256 → RGB (para resolver Color::Indexed en el SVG).
fn idx_to_rgb(i: u8) -> (u8, u8, u8) {
    match i {
        0 => (0, 0, 0), 1 => (128, 0, 0), 2 => (0, 128, 0), 3 => (128, 128, 0),
        4 => (0, 0, 128), 5 => (128, 0, 128), 6 => (0, 128, 128), 7 => (192, 192, 192),
        8 => (128, 128, 128), 9 => (255, 0, 0), 10 => (0, 255, 0), 11 => (255, 255, 0),
        12 => (0, 0, 255), 13 => (255, 0, 255), 14 => (0, 255, 255), 15 => (255, 255, 255),
        16..=231 => {
            let n = i - 16;
            let r = n / 36; let g = (n % 36) / 6; let b = n % 6;
            let step = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
            (step(r), step(g), step(b))
        }
        232..=255 => { let v = 8 + (i - 232) * 10; (v, v, v) }
    }
}

fn hex(c: (u8, u8, u8)) -> String { format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2) }

fn color_hex(c: Color, default: (u8, u8, u8)) -> String {
    match c {
        Color::Rgb(r, g, b) => hex((r, g, b)),
        Color::Indexed(i) => hex(idx_to_rgb(i)),
        _ => hex(default),
    }
}

/// Renderiza la pantalla a SVG en el tamaño dado (columnas × filas).
pub fn render_svg(app: &App, width: u16, height: u16) -> String {
    render_svg_with(|f| app.render(f), width, height)
}

/// Renderiza un dibujo arbitrario a SVG con el mismo backend de prueba.
pub fn render_svg_with(draw: impl Fn(&mut Frame), width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("test backend");
    terminal.draw(|f| draw(f)).expect("draw");
    let buf = terminal.backend().buffer();

    let w = width * CELL_W;
    let h = height * CELL_H;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}' \
         font-family='JetBrains Mono, ui-monospace, monospace' font-size='14'>\n"
    ));
    out.push_str(&format!("<rect width='{w}' height='{h}' fill='#14171a'/>\n"));

    for y in 0..height {
        for x in 0..width {
            let cell = &buf[(x, y)];
            let mut fg = cell.fg;
            let mut bg = cell.bg;
            let reversed = cell.modifier.contains(ratatui::style::Modifier::REVERSED);
            if reversed { std::mem::swap(&mut fg, &mut bg); }
            let bg_hex = color_hex(bg, (0x14, 0x17, 0x1a));
            let fg_hex = color_hex(fg, (0xe8, 0xe6, 0xe1));
            let px = x * CELL_W;
            let py = y * CELL_H;
            if bg != Color::Reset || reversed {
                out.push_str(&format!(
                    "<rect x='{px}' y='{py}' width='{CELL_W}' height='{CELL_H}' fill='{bg_hex}'/>\n"
                ));
            }
            let sym = cell.symbol();
            if sym != " " && !sym.is_empty() {
                let bold = cell.modifier.contains(ratatui::style::Modifier::BOLD);
                let dim = cell.modifier.contains(ratatui::style::Modifier::DIM);
                let weight = if bold { " font-weight='700'" } else { "" };
                let opacity = if dim { " opacity='0.55'" } else { "" };
                let esc = sym.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
                let ty = py + 12;
                out.push_str(&format!(
                    "<text x='{px}' y='{ty}' fill='{fg_hex}'{weight}{opacity}>{esc}</text>\n"
                ));
            }
        }
    }
    out.push_str("</svg>\n");
    out
}

/// Volcado de texto plano (inspección rápida de la grilla).
pub fn render_text(app: &App, width: u16, height: u16) -> String {
    render_text_with(|f| app.render(f), width, height)
}

/// Volcado de texto plano de un dibujo arbitrario.
pub fn render_text_with(draw: impl Fn(&mut Frame), width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("test backend");
    terminal.draw(|f| draw(f)).expect("draw");
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..height {
        for x in 0..width {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}