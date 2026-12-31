//! Agent27 — agent harness CLI (ratatui + rig).
//!
//! Este binario entrega el sistema de estilo "Tinta de datos" y el shell
//! multi-panel de la pantalla principal. La lógica del agente (rig) se enchufa
//! sobre `App`; los datos actuales son una demo sintética bilingüe etiquetada.
//!
//! Uso:
//!   agent27                      TUI interactivo (ES, profundidad detectada)
//!   agent27 --lang en            interfaz en inglés
//!   agent27 --depth 256          forzar fallback xterm-256 (tmux/SSH)
//!   agent27 --depth mono         monocromo (estado por glifo + peso)
//!   agent27 --capture <dir>      renderiza SVG/texto en los tamaños de envío

mod agent;
mod app;
mod capture;
mod theme;
mod widgets;

use app::{App, Focus, Screen};
use std::io;
use theme::{Depth, Lang};

#[tokio::main]
async fn main() -> io::Result<()> {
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
    run_tui(lang, depth).await
}

/// Banco de pruebas visual: renderiza las pantallas en los tamaños de envío.
fn run_capture(dir: &str) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let sizes = [(80u16, 24u16), (120, 40), (200, 60)];
    let langs = [Lang::Es, Lang::En];
    let depths = [Depth::TrueColor, Depth::Ansi256, Depth::Mono];
    for &l in &langs {
        for &d in &depths {
            let app = App::demo(l, d);
            let start = App::start(l, d);
            for (w, h) in sizes {
                let tag = format!("{}-{}-{w}x{h}", l.code().to_lowercase(), depth_name(d));
                let svg = capture::render_svg(&app, w, h);
                std::fs::write(format!("{dir}/{tag}.svg"), svg)?;
                let txt = capture::render_text(&app, w, h);
                std::fs::write(format!("{dir}/{tag}.txt"), txt)?;
                let start_tag = format!("inicio-{}-{}-{w}x{h}", l.code().to_lowercase(), depth_name(d));
                let svg = capture::render_svg(&start, w, h);
                std::fs::write(format!("{dir}/{start_tag}.svg"), svg)?;
                let txt = capture::render_text(&start, w, h);
                std::fs::write(format!("{dir}/{start_tag}.txt"), txt)?;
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

/// Restaura la terminal a su estado normal. Se usa tanto en la salida limpia
/// como en el `Drop` de la guarda y en el hook de pánico, para que ningún `?`
/// ni panic deje la terminal en raw mode / alternate screen.
fn restore_terminal() {
    use crossterm::event::PopKeyboardEnhancementFlags;
    use crossterm::terminal::{disable_raw_mode, LeaveAlternateScreen};
    use crossterm::{cursor, execute};
    use std::io::Write;
    let _ = execute!(io::stdout(), PopKeyboardEnhancementFlags);
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen, cursor::Show);
    let _ = io::stdout().flush();
}

/// Guarda RAII: al salir de `run_tui` por cualquier vía (return, `?`, panic con
/// unwind) restaura la terminal.
struct TerminalGuard;
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

/// Dispatch de teclas sobre `App`. Devuelve `true` cuando hay que salir. Las
/// letras imprimibles SIEMPRE van al input: aprobar, rechazar, salir y el
/// scroll usan modificadores (Ctrl) para no chocar con la escritura. Cuando
/// Enter envía un mensaje, el texto se entrega a `on_submit`.
fn handle_key_with(
    app: &mut App,
    key: crossterm::event::KeyEvent,
    on_submit: &mut dyn FnMut(String),
) -> bool {
    use crossterm::event::{KeyCode, KeyModifiers};
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    if matches!(key.code, KeyCode::Char('c')) && ctrl {
        return true;
    }
    if app.screen == Screen::Start {
        let plain_enter = matches!(key.code, KeyCode::Enter)
            && !key.modifiers.intersects(KeyModifiers::SHIFT | KeyModifiers::CONTROL | KeyModifiers::ALT);
        if plain_enter {
            app.enter_workspace();
        }
        return false;
    }
    match key.code {
        KeyCode::Char('y') if ctrl && app.pending > 0 => app.approve(true),
        KeyCode::Char('n') if ctrl && app.pending > 0 => app.approve(false),
        KeyCode::Char('j') if ctrl => app.page_down(),
        KeyCode::Char('k') if ctrl => app.page_up(),
        KeyCode::Tab => app.focus = app.focus.next(),
        KeyCode::PageUp => app.page_up(),
        KeyCode::PageDown => app.page_down(),
        KeyCode::Enter => {
            // Ctrl/Shift/Alt+Enter insertan un salto de línea (prompt multilínea);
            // Enter pelado envía el mensaje completo.
            if key.modifiers.intersects(KeyModifiers::SHIFT | KeyModifiers::CONTROL | KeyModifiers::ALT) {
                app.insert_newline();
            } else if let Some(text) = app.submit() {
                on_submit(text);
            }
        }
        KeyCode::Backspace => app.delete_back(),
        KeyCode::Delete => app.delete_forward(),
        KeyCode::Left if ctrl => app.move_word(-1),
        KeyCode::Right if ctrl => app.move_word(1),
        KeyCode::Left => app.move_left(),
        KeyCode::Right => app.move_right(),
        KeyCode::Up => app.move_vertical(-1),
        KeyCode::Down => app.move_vertical(1),
        KeyCode::Home => app.move_home(),
        KeyCode::End => app.move_end(),
        KeyCode::Char(c) if !ctrl && !alt => app.insert_char(c),
        _ => {}
    }
    false
}

async fn run_tui(lang: Lang, depth: Depth) -> io::Result<()> {
    use crossterm::event::{Event, EventStream};
    use crossterm::terminal::{enable_raw_mode, EnterAlternateScreen};
    use crossterm::execute;
    use futures::StreamExt;
    use ratatui::backend::CrosstermBackend;
    use ratatui::Terminal;

    // Hook de pánico encadenado: restaura la terminal antes de imprimir el
    // pánico, y luego delega en el hook anterior.
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        prev_hook(info);
    }));

    enable_raw_mode()?;
    let _guard = TerminalGuard;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Protocolo kitty: permite distinguir Ctrl/Shift/Alt+Enter del Enter pelado.
    // Se revierte en restore_terminal (guarda + hook de pánico).
    {
        use crossterm::event::{KeyboardEnhancementFlags, PushKeyboardEnhancementFlags};
        let _ = execute!(
            terminal.backend_mut(),
            PushKeyboardEnhancementFlags(
                KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                    | KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS
            )
        );
    }

    let mut app = App::start(lang, depth);
    let mut agent: Option<rig::Agent> = None;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<agent::AgentEvent>();
    let mut events = EventStream::new();
    let result: io::Result<Option<String>> = loop {
        terminal.draw(|f| app.render(f))?;
        tokio::select! {
            maybe_event = events.next() => {
                match maybe_event {
                    Some(Ok(Event::Key(key))) => {
                        let was_start = app.screen == Screen::Start;
                        let quit = {
                            let mut on_submit = |text: String| {
                                let agent = agent
                                    .clone()
                                    .expect("agente inicializado al entrar al workspace");
                                let tx = tx.clone();
                                tokio::spawn(agent::stream_prompt(agent, text, tx));
                            };
                            handle_key_with(&mut app, key, &mut on_submit)
                        };
                        if quit {
                            break Ok(None);
                        }
                        if was_start && app.screen == Screen::Workspace {
                            match agent::build_agent() {
                                Ok(built) => agent = Some(built),
                                Err(err) => break Ok(Some(err)),
                            }
                        }
                    }
                    Some(Err(err)) => break Err(err),
                    None => break Ok(None),
                    _ => {}
                }
            }
            maybe_agent = rx.recv() => {
                if let Some(event) = maybe_agent {
                    app.apply_agent_event(event);
                }
            }
        }
    };

    terminal.show_cursor()?;
    drop(_guard);
    let outcome = result?;
    if let Some(err) = outcome {
        eprintln!("no se pudo iniciar el agente: {err}");
        eprintln!("exportá DEEPSEEK_API_KEY y volvé a intentar");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn handle_key(app: &mut App, key: KeyEvent) -> bool {
        handle_key_with(app, key, &mut |_| {})
    }

    fn key(c: char) -> KeyEvent { KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE) }
    fn ctrl(c: char) -> KeyEvent { KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL) }

    #[test]
    fn first_letter_never_triggers_shortcuts() {
        // Con el input vacío, la primera letra de "quiero"/"ya"/"no" debe
        // escribirse, no salir ni aprobar/rechazar.
        for c in ['q', 'y', 'n'] {
            let mut app = App::demo(Lang::Es, Depth::TrueColor);
            let quit = handle_key(&mut app, key(c));
            assert!(!quit, "'{c}' no debe salir");
            assert_eq!(app.input, c.to_string());
            assert_eq!(app.pending, 1, "'{c}' no debe aprobar/rechazar");
        }
    }

    #[test]
    fn typing_is_always_literal() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        for c in "ya que estás".chars() {
            handle_key(&mut app, key(c));
        }
        assert_eq!(app.input, "ya que estás");
        assert_eq!(app.pending, 1);
    }

    #[test]
    fn ctrl_y_approves_and_ctrl_n_rejects() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        assert!(!handle_key(&mut app, ctrl('y')));
        assert_eq!(app.pending, 0);
        assert!(app.turns.iter().any(|t| matches!(t, app::Turn::Resolved { yes: true })));

        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        handle_key(&mut app, ctrl('n'));
        assert!(app.turns.iter().any(|t| matches!(t, app::Turn::Resolved { yes: false })));
    }

    #[test]
    fn ctrl_c_quits_even_while_composing() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = "hola".into();
        assert!(handle_key(&mut app, ctrl('c')));
    }

    #[test]
    fn ctrl_j_k_scroll() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.conv_scroll_max.set(10);
        handle_key(&mut app, ctrl('k')); // subir
        assert_eq!(app.conv_from_bottom, 3);
        handle_key(&mut app, ctrl('j')); // bajar
        assert_eq!(app.conv_from_bottom, 0);
    }

    #[test]
    fn enter_submits_and_tab_cycles_focus() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = "hola".into();
        handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(app.input.is_empty());
        let f0 = app.focus;
        handle_key(&mut app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert_ne!(app.focus, f0);
    }

    #[test]
    fn start_enter_enters_workspace_without_submitting() {
        let mut app = App::start(Lang::Es, Depth::TrueColor);
        let mut sent = None;
        let quit = handle_key_with(
            &mut app,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut |text| sent = Some(text),
        );
        assert!(!quit);
        assert_eq!(app.screen, Screen::Workspace);
        assert!(sent.is_none());
    }

    #[test]
    fn start_ignores_letters_and_modified_enter() {
        let mut app = App::start(Lang::Es, Depth::TrueColor);
        handle_key_with(&mut app, key('a'), &mut |_| {});
        assert_eq!(app.screen, Screen::Start);
        assert!(app.input.is_empty());
        handle_key_with(
            &mut app,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT),
            &mut |_| {},
        );
        assert_eq!(app.screen, Screen::Start);
    }

    #[test]
    fn start_ctrl_c_quits() {
        let mut app = App::start(Lang::Es, Depth::TrueColor);
        assert!(handle_key_with(&mut app, ctrl('c'), &mut |_| {}));
    }

    #[test]
    fn plain_enter_delivers_text_to_on_submit() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = "hola".into();
        let mut sent = None;
        let quit = handle_key_with(
            &mut app,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut |text| sent = Some(text),
        );
        assert!(!quit);
        assert_eq!(sent.as_deref(), Some("hola"));
    }

    #[test]
    fn modified_enter_inserts_newline_not_submit() {
        for mods in [KeyModifiers::SHIFT, KeyModifiers::CONTROL, KeyModifiers::ALT] {
            let mut app = App::demo(Lang::Es, Depth::TrueColor);
            app.input = "hola".into();
            app.input_pos = 4;
            let quit = handle_key(&mut app, KeyEvent::new(KeyCode::Enter, mods));
            assert!(!quit);
            assert_eq!(app.input, "hola\n", "con {mods:?} debe insertar salto, no enviar");
            assert_eq!(app.pending, 1);
        }
    }

    #[test]
    fn plain_enter_submits_multiline_with_spaces() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = "línea uno\n\n  línea tres  ".into();
        handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(app.input.is_empty());
        assert!(app.turns.iter().any(|t| matches!(t, app::Turn::User(s) if s == "línea uno\n\n  línea tres  ")));
    }

    #[test]
    fn spaces_are_literal_and_backspace_crosses_newline() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        for c in "a  b".chars() {
            handle_key(&mut app, key(c));
        }
        assert_eq!(app.input, "a  b");
        handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL));
        assert_eq!(app.input, "a  b\n");
        handle_key(&mut app, KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
        assert_eq!(app.input, "a  b");
    }

    #[test]
    fn arrow_keys_move_cursor_in_input() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        for c in "abc\ndef".chars() {
            handle_key(&mut app, key(c));
        }
        assert_eq!(app.input_pos, 7);
        handle_key(&mut app, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
        assert_eq!(app.input_pos, 6);
        handle_key(&mut app, KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
        assert_eq!(app.input_pos, 2); // col 2 en "abc"
        handle_key(&mut app, KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
        assert_eq!(app.input_pos, 0);
        handle_key(&mut app, KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        assert_eq!(app.input_pos, 3);
        handle_key(&mut app, KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE));
        assert_eq!(app.input, "abcdef");
        assert_eq!(app.input_pos, 3);
    }

    #[test]
    fn ctrl_arrows_jump_words() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        for c in "uno dos tres".chars() {
            handle_key(&mut app, key(c));
        }
        handle_key(&mut app, KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL));
        assert_eq!(app.input_pos, 8); // inicio de "tres"
    }
}
