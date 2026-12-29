//! Agent27 — agent harness CLI (ratatui + rig).
//!
//! Este binario entrega el sistema de estilo "Tinta de datos" y el shell
//! multi-panel de la pantalla principal. La lógica del agente (rig) se enchufa
//! sobre `App`; los datos actuales son una demo sintética etiquetada.
//!
//! Uso:
//!   agent27                      TUI interactivo (ES, truecolor detectado)
//!   agent27 --lang en            interfaz en inglés
//!   agent27 --depth 256          forzar fallback xterm-256 (tmux/SSH)
//!   agent27 --depth mono         monocromo (estado por glifo + peso)
//!   agent27 --capture <dir>      renderiza SVG/texto en los tamaños de envío

mod app;
mod capture;
mod theme;
mod widgets;

use app::{App, Focus};
use std::io;
use std::time::Duration;
use theme::{Depth, Lang};

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = Lang::Es;
    let mut depth = Depth::detect();
    let mut capture_dir: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--lang" => { i += 1; lang = Lang::parse(args.get(i).map(|s| s.as_str()).unwrap_or("es")); }
            "--depth" => {
                i += 1;
                depth = match args.get(i).map(|s| s.as_str()).unwrap_or("") {
                    "256" | "ansi256" => Depth::Ansi256,
                    "mono" => Depth::Mono,
                    _ => Depth::TrueColor,
                };
            }
            "--capture" => { i += 1; capture_dir = args.get(i).cloned(); }
            other => eprintln!("argumento desconocido: {other}"),
        }
        i += 1;
    }

    if let Some(dir) = capture_dir {
        return run_capture(&dir);
    }
    run_tui(lang, depth)
}

/// Banco de pruebas visual: renderiza la pantalla en los tamaños de envío.
fn run_capture(dir: &str) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let sizes = [(80u16, 24u16), (120, 40), (200, 60)];
    let langs = [Lang::Es, Lang::En];
    let depths = [Depth::TrueColor, Depth::Ansi256, Depth::Mono];
    for &l in &langs {
        for &d in &depths {
            let app = App::demo(l, d);
            for (w, h) in sizes {
                let tag = format!("{}-{}-{w}x{h}", l.code().to_lowercase(), depth_name(d));
                let svg = capture::render_svg(&app, w, h);
                std::fs::write(format!("{dir}/{tag}.svg"), svg)?;
                let txt = capture::render_text(&app, w, h);
                std::fs::write(format!("{dir}/{tag}.txt"), txt)?;
            }
        }
    }
    // Capturas de foco en truecolor ES: el panel activo enciende su sparkline.
    for (focus, name) in [(Focus::Conversation, "focus-conv"), (Focus::Activity, "focus-act"), (Focus::State, "focus-state")] {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.focus = focus;
        std::fs::write(format!("{dir}/{name}.svg"), capture::render_svg(&app, 120, 40))?;
    }
    println!("capturas escritas en {dir}/");
    Ok(())
}

fn depth_name(d: Depth) -> &'static str {
    match d { Depth::TrueColor => "truecolor", Depth::Ansi256 => "256", Depth::Mono => "mono" }
}

fn run_tui(lang: Lang, depth: Depth) -> io::Result<()> {
    use crossterm::event::{self, Event, KeyCode, KeyModifiers};
    use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
    use crossterm::execute;
    use ratatui::backend::CrosstermBackend;
    use ratatui::Terminal;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::demo(lang, depth);
    let result = loop {
        terminal.draw(|f| app.render(f))?;
        if event::poll(Duration::from_millis(120))? {
            if let Event::Key(key) = event::read()? {
                let composing = !app.input.is_empty();
                match key.code {
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break Ok(()),
                    KeyCode::Char('q') if !composing => break Ok(()),
                    KeyCode::Tab => app.focus = app.focus.next(),
                    KeyCode::PageUp => app.conv_from_bottom = app.conv_from_bottom.saturating_add(3),
                    KeyCode::PageDown => app.conv_from_bottom = app.conv_from_bottom.saturating_sub(3),
                    KeyCode::Enter => app.submit(),
                    KeyCode::Backspace => { app.input.pop(); }
                    KeyCode::Char('y') if app.pending > 0 && !composing => app.approve(true),
                    KeyCode::Char('n') if app.pending > 0 && !composing => app.approve(false),
                    KeyCode::Char(c) => app.input.push(c),
                    _ => {}
                }
            }
        }
        app.tick = app.tick.wrapping_add(1);
    };

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}