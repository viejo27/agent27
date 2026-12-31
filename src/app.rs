//! Estado de la pantalla principal y composición del shell multi-panel.
//! Los datos de demostración son sintéticos, bilingües y se etiquetan como tales.
//!
//! Data-ink: cada panel hace un trabajo distinto. La conversación es la
//! transcripción (eventos con su archivo/comando) + el diff que se aprueba;
//! la actividad es el agregado por herramienta + la sparkline de token/s; el
//! estado es la latencia + los campos no redundantes. Nada se espeja.

use crate::agent::AgentEvent;
use crate::theme::{Depth, GLYPH_ONSET, Lang, Palette, StateKind};
use crate::widgets::{self, DiffKind};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};
use ratatui::Frame;
use std::cell::Cell;

/// Pantalla activa: portada de inicio o shell de trabajo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen { Start, Workspace }

/// Panel con foco. El activo lleva marca ●; los demás van desaturados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus { Conversation, Activity, State }

impl Focus {
    pub fn next(self) -> Self {
        match self {
            Focus::Conversation => Focus::Activity,
            Focus::Activity => Focus::State,
            Focus::State => Focus::Conversation,
        }
    }
}

/// Un evento de la transcripción, con su objeto (archivo/comando).
#[derive(Clone)]
pub enum Turn {
    User(String),
    Agent(String),
    Tool { name: &'static str, object: String, detail: String, state: StateKind },
    Ask,
    /// La aprobación ya se contestó: el prompt [Ctrl+Y/Ctrl+N] se reemplaza por
    /// la decisión tomada, para que no quede una pregunta viva en pantalla.
    Resolved { yes: bool },
}

/// Una entrada del log de actividad (se agrega por herramienta al mostrar).
#[derive(Clone)]
pub struct Tool {
    pub name: &'static str,
    pub state: StateKind,
}

/// Textos de interfaz bilingües. Nada de español fijo fuera de este bloque.
pub struct Strings {
    pub conversation: &'static str,
    pub activity: &'static str,
    pub state: &'static str,
    pub synthetic: &'static str,
    pub hints_base: &'static str,
    pub hints_approval: &'static str,
    pub hints_scroll: &'static str,
    pub input_hint: &'static str,
    pub approve: &'static str,
    pub approve_keys: &'static str,
    pub you: &'static str,
    pub proposed_diff: &'static str,
    pub applied: &'static str,
    pub rejected: &'static str,
    pub model: &'static str,
    pub diff: &'static str,
    pub branch: &'static str,
    pub approvals: &'static str,
    pub start_connect: &'static str,
    pub start_no_provider: &'static str,
    pub start_hints: &'static str,
}

pub fn strings(lang: Lang) -> Strings {
    match lang {
        Lang::Es => Strings {
            conversation: "Conversación",
            activity: "Actividad",
            state: "Estado",
            synthetic: "sintético",
            hints_base: "Ctrl+C salir · Tab",
            hints_approval: " · Ctrl+Y/N aprobar",
            hints_scroll: " · Ctrl+J/K scroll",
            input_hint: "Enter envía · Ctrl/Shift/Alt+Enter salto",
            approve: "¿Aplico el diff?",
            approve_keys: "[Ctrl+Y/Ctrl+N]",
            you: "VOS",
            proposed_diff: "DIFF PROPUESTO",
            applied: "aplicado",
            rejected: "rechazado",
            model: "modelo",
            diff: "diff",
            branch: "branch",
            approvals: "aprobaciones",
            start_connect: "conecta un proveedor",
            start_no_provider: "sin proveedor",
            start_hints: "Ctrl+C salir · Enter demo",
        },
        Lang::En => Strings {
            conversation: "Conversation",
            activity: "Activity",
            state: "State",
            synthetic: "synthetic",
            hints_base: "Ctrl+C quit · Tab",
            hints_approval: " · Ctrl+Y/N approve",
            hints_scroll: " · Ctrl+J/K scroll",
            input_hint: "Enter sends · Ctrl/Shift/Alt+Enter newline",
            approve: "Apply the diff?",
            approve_keys: "[Ctrl+Y/Ctrl+N]",
            you: "YOU",
            proposed_diff: "PROPOSED DIFF",
            applied: "applied",
            rejected: "rejected",
            model: "model",
            diff: "diff",
            branch: "branch",
            approvals: "approvals",
            start_connect: "connect a provider",
            start_no_provider: "no provider",
            start_hints: "Ctrl+C quit · Enter demo",
        },
    }
}

/// Byte offset del i-ésimo carácter de `s`.
fn char_byte(s: &str, i: usize) -> usize {
    s.char_indices().nth(i).map(|(b, _)| b).unwrap_or(s.len())
}

/// Cantidad de líneas del texto (saltos `\n` + 1).
fn count_lines(s: &str) -> usize {
    s.chars().filter(|&c| c == '\n').count() + 1
}

fn start_centered(frame: &mut Frame, area: Rect, y: u16, line: Line<'static>, p: &Palette) {
    if y >= area.y + area.height {
        return;
    }
    let r = Rect { x: area.x, y, width: area.width, height: 1 };
    frame.render_widget(Paragraph::new(line).alignment(Alignment::Center).style(p.body()), r);
}

fn start_accent_bold(p: &Palette) -> Style {
    p.accent().bg(p.ground()).add_modifier(Modifier::BOLD)
}

pub struct App {
    pub screen: Screen,
    pub lang: Lang,
    pub palette: Palette,
    pub focus: Focus,
    pub input: String,
    /// Índice de carácter del cursor dentro de `input` (puede haber `\n`).
    pub input_pos: usize,
    pub pending: usize,
    /// Hay una respuesta del agente llegando por streaming.
    pub streaming: bool,
    /// Índice de `turns` del `Turn::Agent` que recibe los fragmentos actuales.
    pub stream_turn: Option<usize>,
    /// Desplazamiento de la conversación desde el fondo (0 = anclado al fondo,
    /// lo más reciente y el diff visible). Ctrl+K/PageUp suben, Ctrl+J/PageDown
    /// bajan.
    pub conv_from_bottom: u16,
    /// Tope de scroll calculado en el render (total envuelto − viewport). Evita
    /// pasarse del principio y que luego bajar parezca no responder.
    pub conv_scroll_max: Cell<usize>,
    pub turns: Vec<Turn>,
    pub activity: Vec<Tool>,
    pub token_spark: Vec<u64>,
    pub latency_spark: Vec<u64>,
    pub token_onset: usize,
    pub latency_onset: usize,
    pub diff_files: Vec<(&'static str, u64, u64)>,
    pub diff_snippet: Vec<(DiffKind, String)>,
    pub repo: &'static str,
    pub model: &'static str,
    pub session: &'static str,
    pub branch: &'static str,
    pub diffstat: &'static str,
    pub diff_hash: &'static str,
    pub tokens: &'static str,
    pub latency: &'static str,
}

impl App {
    /// Demo sintética bilingüe: el agente propone un theme module y espera
    /// aprobación. El contenido de los turnos se genera según el idioma.
    pub fn demo(lang: Lang, depth: Depth) -> Self {
        let (user, agent1, agent2) = match lang {
            Lang::Es => (
                "agregá un theme module con tokens de color y fallback 256",
                "Creo src/theme.rs con la paleta semántica. Leo el manifest y propongo el diff…",
                "El token accent cae a 256 colores con el mismo rol semántico.",
            ),
            Lang::En => (
                "add a theme module with color tokens and a 256 fallback",
                "Creating src/theme.rs with the semantic palette. Reading the manifest and proposing the diff…",
                "The accent token falls back to 256 colors with the same semantic role.",
            ),
        };
        Self {
            screen: Screen::Workspace,
            lang,
            palette: Palette::new(depth),
            focus: Focus::Conversation,
            input: String::new(),
            input_pos: 0,
            pending: 1,
            streaming: false,
            stream_turn: None,
            conv_from_bottom: 0,
            conv_scroll_max: Cell::new(0),
            turns: vec![
                Turn::User(user.into()),
                Turn::Agent(agent1.into()),
                Turn::Tool { name: "read_file", object: "Cargo.toml".into(), detail: "18ms".into(), state: StateKind::Ok },
                Turn::Tool { name: "edit", object: "src/theme.rs".into(), detail: "+42 −1".into(), state: StateKind::Pending },
                Turn::Tool { name: "cargo check", object: ".".into(), detail: "0 warnings".into(), state: StateKind::Ok },
                Turn::Agent(agent2.into()),
                Turn::Ask,
            ],
            activity: vec![
                Tool { name: "agent", state: StateKind::Running },
                Tool { name: "read_file", state: StateKind::Ok },
                Tool { name: "read_file", state: StateKind::Ok },
                Tool { name: "read_file", state: StateKind::Ok },
                Tool { name: "edit", state: StateKind::Pending },
                Tool { name: "cargo check", state: StateKind::Ok },
            ],
            token_spark: vec![8, 12, 9, 16, 14, 20, 24, 22, 18, 15, 11, 9],
            latency_spark: vec![10, 14, 12, 18, 16, 13, 11, 9],
            token_onset: 6,
            latency_onset: 3,
            diff_files: vec![("src/theme.rs", 42, 1), ("Cargo.toml", 1, 0)],
            diff_snippet: vec![
                (DiffKind::Header, "@@ -1,4 +1,6 @@".into()),
                (DiffKind::Ctx, " use ratatui::style::{Color, Style};".into()),
                (DiffKind::Del, "pub const ACCENT: (u8,u8,u8) = (0xc8,0x45,0x2c);".into()),
                (DiffKind::Add, "pub const GROUND: Token = Token::new((0x14,0x17,0x1a), 234);".into()),
                (DiffKind::Add, "pub const INK: Token = Token::new((0xe8,0xe6,0xe1), 255);".into()),
                (DiffKind::Add, "pub const DATA: Token = Token::new((0xd8,0x55,0x3c), 167);".into()),
            ],
            repo: "~/code/agent27",
            model: "rig:claude-sonnet",
            session: "s-27",
            branch: "main",
            diffstat: "+43 −1",
            diff_hash: "a3f9c2",
            tokens: "12.4k",
            latency: "240ms",
        }
    }

    /// Arranque real: portada de inicio con el demo sintético listo detrás.
    pub fn start(lang: Lang, depth: Depth) -> Self {
        let mut app = Self::demo(lang, depth);
        app.screen = Screen::Start;
        app
    }

    /// Enter en la portada: pasa al shell de trabajo (demo sintética).
    pub fn enter_workspace(&mut self) {
        self.screen = Screen::Workspace;
    }

    /// Aprobar/rechazar el diff pendiente: un solo paso de redraw, sin tween.
    /// El prompt se reemplaza por la decisión y la vista reancla al fondo.
    pub fn approve(&mut self, yes: bool) {
        let s = strings(self.lang);
        let detail = if yes { s.applied } else { s.rejected };
        for t in &mut self.turns {
            match t {
                Turn::Tool { state, detail: d, .. } if *state == StateKind::Pending => {
                    *state = if yes { StateKind::Ok } else { StateKind::Error };
                    *d = detail.into();
                }
                Turn::Ask => *t = Turn::Resolved { yes },
                _ => {}
            }
        }
        for t in &mut self.activity {
            if t.state == StateKind::Pending {
                t.state = if yes { StateKind::Ok } else { StateKind::Error };
            }
        }
        self.pending = self.pending.saturating_sub(1);
        self.conv_from_bottom = 0;
    }

    /// Inserta un carácter en el cursor (no al final) y avanza el cursor.
    pub fn insert_char(&mut self, c: char) {
        let byte = char_byte(&self.input, self.input_pos);
        self.input.insert(byte, c);
        self.input_pos += 1;
    }

    /// Inserta un salto de línea en el cursor.
    pub fn insert_newline(&mut self) {
        let byte = char_byte(&self.input, self.input_pos);
        self.input.insert(byte, '\n');
        self.input_pos += 1;
    }

    /// Borra el carácter anterior al cursor; en un borde de línea, fusiona con la
    /// línea anterior (come el `\n`).
    pub fn delete_back(&mut self) {
        if self.input_pos == 0 { return; }
        let (prev, _) = self.prev_char_bounds(self.input_pos);
        self.input.remove(prev);
        self.input_pos -= 1;
    }

    /// Borra el carácter siguiente al cursor; en un borde de línea, fusiona la
    /// línea actual con la siguiente (come el `\n`).
    pub fn delete_forward(&mut self) {
        let len = self.input.chars().count();
        if self.input_pos >= len { return; }
        let byte = char_byte(&self.input, self.input_pos);
        self.input.remove(byte);
    }

    fn char_at(&self, i: usize) -> char {
        self.input.chars().nth(i).unwrap_or('\0')
    }

    /// (inicio, fin) de índices de caracteres del carácter anterior a `i`.
    fn prev_char_bounds(&self, i: usize) -> (usize, usize) {
        (i - 1, i)
    }

    pub fn move_left(&mut self) {
        if self.input_pos > 0 { self.input_pos -= 1; }
    }

    pub fn move_right(&mut self) {
        let len = self.input.chars().count();
        if self.input_pos < len { self.input_pos += 1; }
    }

    pub fn move_home(&mut self) {
        // Inicio de la línea actual: retrocede hasta el '\n' anterior o 0.
        self.input_pos = self.line_start(self.input_pos);
    }

    pub fn move_end(&mut self) {
        // Fin de la línea actual: avanza hasta el '\n' siguiente o el len.
        self.input_pos = self.line_end(self.input_pos);
    }

    fn line_start(&self, i: usize) -> usize {
        let mut j = i;
        while j > 0 && self.char_at(j - 1) != '\n' { j -= 1; }
        j
    }

    fn line_end(&self, i: usize) -> usize {
        let len = self.input.chars().count();
        let mut j = i;
        while j < len && self.char_at(j) != '\n' { j += 1; }
        j
    }

    /// Mover verticalmente manteniendo la columna, clampeada al largo de cada
    /// línea. `dir` -1 arriba, +1 abajo.
    pub fn move_vertical(&mut self, dir: i32) {
        let len = self.input.chars().count();
        if len == 0 { return; }
        let col = self.input_pos - self.line_start(self.input_pos);
        // Índice de línea en el que estamos.
        let line = self.input.chars().take(self.input_pos).filter(|&c| c == '\n').count();
        let target_line = (line as i32 + dir).clamp(0, (count_lines(&self.input) - 1) as i32) as usize;
        if target_line == line { return; }
        // Inicio de la línea destino.
        let mut pos = 0;
        for _ in 0..target_line {
            pos += self.input.chars().skip(pos).position(|c| c == '\n').map_or(len - pos, |p| p + 1);
        }
        let line_len = self.line_end(pos) - pos;
        self.input_pos = pos + col.min(line_len);
    }

    /// Salto de palabra: Ctrl+Left/Right. En un borde de línea cruza la línea.
    pub fn move_word(&mut self, dir: i32) {
        let len = self.input.chars().count();
        if dir > 0 {
            let mut i = self.input_pos;
            while i < len && self.char_at(i).is_whitespace() { i += 1; }
            while i < len && !self.char_at(i).is_whitespace() { i += 1; }
            self.input_pos = i.min(len);
        } else {
            let mut i = self.input_pos;
            while i > 0 && self.char_at(i - 1).is_whitespace() { i -= 1; }
            while i > 0 && !self.char_at(i - 1).is_whitespace() { i -= 1; }
            self.input_pos = i;
        }
    }

    /// Enter envía el texto compuesto como un turno nuevo del usuario, abre un
    /// turno vacío del agente que se llenará por streaming y reancla la
    /// conversación al fondo. Devuelve el texto a mandar al agente, o `None`
    /// si no hay nada que enviar o ya hay un stream en curso.
    pub fn submit(&mut self) -> Option<String> {
        if self.input.trim().is_empty() || self.streaming {
            return None;
        }
        let text = std::mem::take(&mut self.input);
        self.input_pos = 0;
        self.turns.push(Turn::User(text.clone()));
        self.turns.push(Turn::Agent(String::new()));
        self.stream_turn = Some(self.turns.len() - 1);
        self.streaming = true;
        self.conv_from_bottom = 0;
        Some(text)
    }

    /// Aplica un evento del stream de rig al turno activo del agente.
    pub fn apply_agent_event(&mut self, event: AgentEvent) {
        match event {
            AgentEvent::Text(chunk) => {
                if let Some(Turn::Agent(text)) = self
                    .stream_turn
                    .and_then(|i| self.turns.get_mut(i))
                {
                    text.push_str(&chunk);
                }
            }
            AgentEvent::Done => {
                self.streaming = false;
                self.stream_turn = None;
            }
            AgentEvent::Error(message) => {
                if let Some(Turn::Agent(text)) = self
                    .stream_turn
                    .and_then(|i| self.turns.get_mut(i))
                {
                    text.push_str(&format!("error: {message}"));
                }
                self.streaming = false;
                self.stream_turn = None;
            }
        }
    }

    /// Subir en la conversación (Ctrl+K / PageUp), con tope en el principio.
    pub fn page_up(&mut self) {
        let max = self.conv_scroll_max.get() as u16;
        self.conv_from_bottom = self.conv_from_bottom.saturating_add(3).min(max);
    }

    /// Bajar en la conversación (Ctrl+J / PageDown), hacia el fondo.
    pub fn page_down(&mut self) {
        self.conv_from_bottom = self.conv_from_bottom.saturating_sub(3);
    }

    /// Agregado por herramienta: cuenta + estado dominante (data-ink, no espejo).
    fn aggregates(&self) -> Vec<(&'static str, usize, StateKind)> {
        let mut out: Vec<(&'static str, usize, StateKind)> = Vec::new();
        for t in &self.activity {
            if let Some(row) = out.iter_mut().find(|(n, _, _)| *n == t.name) {
                row.1 += 1;
                if t.state == StateKind::Pending { row.2 = StateKind::Pending; }
            } else {
                out.push((t.name, 1, t.state));
            }
        }
        out
    }

    fn transcript_lines(&self, s: &Strings) -> Vec<Line<'static>> {
        let p = &self.palette;
        let who = |t: String| Line::from(Span::styled(t, p.secondary()));
        let mut lines = Vec::new();
        for turn in &self.turns {
            match turn {
                Turn::User(text) => {
                    lines.push(who(format!("{} · 21:04", s.you)));
                    for l in text.split('\n') {
                        lines.push(Line::from(Span::styled(l.to_string(), p.body())));
                    }
                    lines.push(Line::from(""));
                }
                Turn::Agent(text) => {
                    lines.push(who("AGENT27".into()));
                    for l in text.split('\n') {
                        lines.push(Line::from(Span::styled(l.to_string(), p.body())));
                    }
                    lines.push(Line::from(""));
                }
                Turn::Tool { name, object, state, .. } => {
                    let label = crate::theme::state_label(self.lang, *state);
                    lines.push(Line::from(vec![
                        Span::styled(format!("{} ", state.glyph()), state.style(p)),
                        Span::styled(format!("{name:<11}"), p.body()),
                        Span::styled(" ".to_string(), p.body()),
                        Span::styled(format!("{object:<14}"), p.secondary()),
                        Span::styled(label.to_string(), state.style(p)),
                    ]));
                }
                Turn::Ask => {
                    lines.push(Line::from(""));
                    lines.push(Line::from(vec![
                        Span::styled(format!("{} ", s.approve), p.body()),
                        Span::styled(s.approve_keys.to_string(), p.accent()),
                        Span::styled(format!(" {}", crate::theme::GLYPH_STREAM), p.accent()),
                    ]));
                }
                Turn::Resolved { yes } => {
                    let (glyph, label, style) = if *yes {
                        (crate::theme::GLYPH_OK, s.applied, p.success())
                    } else {
                        (crate::theme::GLYPH_ERR, s.rejected, p.accent())
                    };
                    lines.push(Line::from(""));
                    lines.push(Line::from(vec![
                        Span::styled(format!("{glyph} "), style),
                        Span::styled(label.to_string(), style),
                    ]));
                }
            }
        }
        lines
    }

    fn diff_lines(&self, width: u16, s: &Strings) -> Vec<Line<'static>> {
        let p = &self.palette;
        let bar_w = width.saturating_sub(28).clamp(6, 40);
        let scale = self.diff_files.iter().map(|(_, a, r)| a + r).max().unwrap_or(1);
        let mut lines = vec![Line::from(Span::styled(s.proposed_diff.to_string(), p.header()))];
        for (file, add, rem) in &self.diff_files {
            lines.push(widgets::diffstat(file, *add, *rem, bar_w, scale, p));
        }
        lines.push(Line::from(""));
        let rows: Vec<(DiffKind, &str)> = self.diff_snippet.iter()
            .map(|(k, t)| (*k, t.as_str())).collect();
        lines.extend(widgets::diff_snippet(&rows, p));
        lines
    }

    /// Scrollbar de la conversación: thumb en el acento, track hairline. Es la
    /// affordance de scroll que hace alcanzable el diff en terminales chicas.
    fn render_scrollbar(&self, frame: &mut Frame, area: Rect, total: usize, vp: usize, pos: usize, p: &Palette) {
        use ratatui::widgets::{Scrollbar, ScrollbarOrientation, ScrollbarState};
        let mut state = ScrollbarState::new(total).position(pos).viewport_content_length(vp);
        let sb = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(None)
            .end_symbol(None)
            .thumb_style(p.accent())
            .track_style(p.border());
        frame.render_stateful_widget(sb, area, &mut state);
    }

    pub fn render(&self, frame: &mut Frame) {
        match self.screen {
            Screen::Start => self.render_start(frame),
            Screen::Workspace => self.render_workspace(frame),
        }
    }

    /// Portada de inicio: wordmark con tracking, regla hairline, frase, firma de
    /// sparkline plana y versión. Sin input falso ni animación.
    fn render_start(&self, frame: &mut Frame) {
        let p = &self.palette;
        let s = strings(self.lang);
        let area = frame.area();
        if area.width == 0 || area.height == 0 {
            return;
        }
        frame.render_widget(Block::default().style(p.body()), area);

        let content_h = 8u16;
        let usable = area.height.saturating_sub(1);
        let y0 = area.y + usable.saturating_sub(content_h) / 2;
        start_centered(
            frame,
            area,
            y0,
            Line::from(vec![
                Span::styled("A G E N T ", p.header()),
                Span::styled("2 7", start_accent_bold(p)),
            ]),
            p,
        );
        start_centered(
            frame,
            area,
            y0 + 2,
            Line::from(Span::styled("─".repeat(35), p.border())),
            p,
        );
        start_centered(
            frame,
            area,
            y0 + 4,
            Line::from(Span::styled(s.start_connect.to_string(), p.body())),
            p,
        );
        let flat: String = (0..8).map(|_| "▁ ").collect::<String>().trim_end().to_string();
        start_centered(
            frame,
            area,
            y0 + 6,
            Line::from(Span::styled(flat, p.secondary().bg(p.ground()))),
            p,
        );
        start_centered(
            frame,
            area,
            y0 + 7,
            Line::from(vec![
                Span::styled(GLYPH_ONSET.to_string(), p.accent().bg(p.ground())),
                Span::styled(" ", p.body()),
                Span::styled(s.start_no_provider.to_string(), p.secondary().bg(p.ground())),
                Span::styled(" · ", p.secondary().bg(p.ground())),
                Span::styled("0", p.readout().bg(p.ground())),
                Span::styled(" tok/s", p.secondary().bg(p.ground())),
            ]),
            p,
        );

        let y = area.y + area.height.saturating_sub(1);
        let version = format!("v{}", env!("CARGO_PKG_VERSION"));
        let inner_x = area.x + 1;
        let inner_w = area.width.saturating_sub(2);
        let rw = (version.chars().count() as u16).min(inner_w);
        let lw = inner_w.saturating_sub(rw);
        if lw > 0 {
            let lr = Rect { x: inner_x, y, width: lw, height: 1 };
            frame.render_widget(
                Paragraph::new(Line::from(Span::styled(s.start_hints.to_string(), p.inactive())))
                    .style(p.body()),
                lr,
            );
        }
        if rw > 0 {
            let rr = Rect { x: inner_x + lw, y, width: rw, height: 1 };
            frame.render_widget(
                Paragraph::new(Line::from(Span::styled(version, p.secondary().bg(p.ground()))))
                    .alignment(Alignment::Right)
                    .style(p.body()),
                rr,
            );
        }
    }

    fn render_workspace(&self, frame: &mut Frame) {
        let p = &self.palette;
        let s = strings(self.lang);
        let area = frame.area();
        // El input crece con sus renglones (hasta un tope) para permitir prompts
        // multilínea; el área de trabajo se encoge acorde.
        let input_lines = widgets::input_lines(&self.input, self.input_pos, p);
        let input_total = Paragraph::new(input_lines.clone())
            .wrap(Wrap { trim: false })
            .line_count(area.width)
            .max(1);
        let input_cap = (area.height / 3).max(1).min(8) as usize;
        let input_h = input_total.min(input_cap) as u16;
        // Auto-scroll: la línea del cursor siempre visible dentro del área.
        let cursor_line = self.input.chars().take(self.input_pos).filter(|&c| c == '\n').count();
        let input_scroll = cursor_line
            .saturating_sub(input_cap.saturating_sub(1))
            .min(input_total.saturating_sub(input_cap));
        let rows = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(input_h),
            Constraint::Length(1),
        ]).split(area);

        frame.render_widget(
            Paragraph::new(widgets::top_bar(
                self.repo, self.model, self.session, self.tokens, self.latency, p,
            )),
            rows[0],
        );

        let [conv, act, state] = widgets::work_areas(rows[1]);
        let inset = |r: Rect| Rect { x: r.x + 1, y: r.y + 1,
            width: r.width.saturating_sub(2), height: r.height.saturating_sub(2) };

        // Conversación: transcripción (medida capada) + diff como gráfico de datos.
        let conv_active = self.focus == Focus::Conversation;
        frame.render_widget(widgets::panel(s.conversation, conv_active, p), conv);
        let ci = inset(conv);
        let transcript = self.transcript_lines(&s);
        if ci.width >= 100 {
            let cols = Layout::horizontal([Constraint::Length(75), Constraint::Min(0)]).split(ci);
            let prose = Rect { width: cols[0].width - 1, ..cols[0] };
            let sb = Rect { x: cols[0].x + cols[0].width - 1, y: cols[0].y, width: 1, height: cols[0].height };
            let para = widgets::conversation(transcript, p);
            let total = para.line_count(prose.width);
            let vp = prose.height as usize;
            self.conv_scroll_max.set(total.saturating_sub(vp));
            let pos = total.saturating_sub(vp).saturating_sub(self.conv_from_bottom as usize);
            frame.render_widget(para.scroll((pos as u16, 0)), prose);
            frame.render_widget(Paragraph::new(self.diff_lines(cols[1].width, &s)), cols[1]);
            if total > vp {
                self.render_scrollbar(frame, sb, total, vp, pos, p);
            }
        } else {
            let prose = Rect { width: ci.width.saturating_sub(1), ..ci };
            let sb = Rect { x: ci.x + ci.width.saturating_sub(1), y: ci.y, width: 1, height: ci.height };
            let cap = prose.width.min(74);
            let capped = Rect { width: cap, ..prose };
            let mut content = transcript;
            content.push(Line::from(""));
            content.extend(self.diff_lines(cap, &s));
            let para = widgets::conversation(content, p);
            let total = para.line_count(cap);
            let vp = capped.height as usize;
            self.conv_scroll_max.set(total.saturating_sub(vp));
            let pos = total.saturating_sub(vp).saturating_sub(self.conv_from_bottom as usize);
            frame.render_widget(para.scroll((pos as u16, 0)), capped);
            if total > vp {
                self.render_scrollbar(frame, sb, total, vp, pos, p);
            }
        }

        // Actividad: sparkline token/s con onset + agregado por herramienta.
        let act_active = self.focus == Focus::Activity;
        frame.render_widget(widgets::panel(s.activity, act_active, p), act);
        let ai = inset(act);
        let ar = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(0),
        ]).split(ai);
        frame.render_widget(widgets::sparkline(&self.token_spark, self.token_onset, p, act_active), ar[0]);
        frame.render_widget(Paragraph::new(widgets::onset_readout("21:04:12", "86", "tok/s", p)), ar[1]);
        let agg_lines: Vec<Line> = self.aggregates().iter().map(|(name, count, st)| {
            let label = crate::theme::state_label(self.lang, *st);
            Line::from(vec![
                Span::styled(format!("{} ", st.glyph()), st.style(p)),
                Span::styled(format!("{name:<12}"), p.body()),
                Span::styled(format!("×{count}  "), p.readout()),
                Span::styled(label.to_string(), st.style(p)),
            ])
        }).collect();
        frame.render_widget(Paragraph::new(agg_lines), ar[2]);

        // Estado: latencia con onset + campos no redundantes (desaturado si inactivo).
        let state_active = self.focus == Focus::State;
        frame.render_widget(widgets::panel(s.state, state_active, p), state);
        let si = inset(state);
        let sr = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(0),
        ]).split(si);
        frame.render_widget(widgets::sparkline(&self.latency_spark, self.latency_onset, p, state_active), sr[0]);
        frame.render_widget(Paragraph::new(widgets::onset_readout("21:04:09", "240", "ms", p)), sr[1]);
        let fields = vec![
            widgets::state_field(s.model, self.model, p),
            widgets::state_field(s.diff, self.diff_hash, p),
            widgets::state_field(s.branch, &format!("{} {}", self.branch, self.diffstat), p),
            widgets::state_field(s.approvals, &self.pending.to_string(), p),
        ];
        let field_style = if state_active { Style::default() } else { p.inactive() };
        frame.render_widget(Paragraph::new(fields).style(field_style), sr[2]);

        // Los hints de aprobación solo se muestran cuando hay algo que aprobar;
        // el scroll se nombra en terminales anchos (descubribilidad), nunca en el
        // mínimo 80×24 donde no cabe.
        let mut hints = s.hints_base.to_string();
        if self.pending > 0 {
            hints.push_str(s.hints_approval);
        }
        if area.width >= 100 {
            hints.push_str(s.hints_scroll);
        }
        // Input multilínea anclado al fondo (el cursor siempre visible). Cuando
        // está vacío, un hint discreto a la derecha nombra las teclas de salto.
        let input_offset = input_scroll;
        frame.render_widget(
            Paragraph::new(input_lines).wrap(Wrap { trim: false }).scroll((input_offset as u16, 0)),
            rows[2],
        );
        if self.input.is_empty() {
            frame.render_widget(
                Paragraph::new(Line::from(Span::styled(s.input_hint.to_string(), p.inactive())))
                    .alignment(Alignment::Right),
                rows[2],
            );
        }
        frame.render_widget(
            Paragraph::new(widgets::status_bar(
                self.branch, self.diffstat, &format!("{}×{}", area.width, area.height),
                self.lang, s.synthetic, &hints, p,
            )),
            rows[3],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_strings_are_localized() {
        let s = strings(Lang::En);
        assert_eq!(s.you, "YOU");
        assert_eq!(s.proposed_diff, "PROPOSED DIFF");
        assert_eq!(s.applied, "applied");
        assert_eq!(s.rejected, "rejected");
        assert_eq!(s.approve_keys, "[Ctrl+Y/Ctrl+N]");
    }

    #[test]
    fn demo_turns_follow_language() {
        let es = App::demo(Lang::Es, Depth::TrueColor);
        let en = App::demo(Lang::En, Depth::TrueColor);
        assert!(matches!(&es.turns[0], Turn::User(t) if t.starts_with("agregá")));
        assert!(matches!(&en.turns[0], Turn::User(t) if t.starts_with("add a theme")));
    }

    #[test]
    fn approve_resolves_the_prompt() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.approve(true);
        assert!(!app.turns.iter().any(|t| matches!(t, Turn::Ask)));
        assert!(app.turns.iter().any(|t| matches!(t, Turn::Resolved { yes: true })));
        assert_eq!(app.pending, 0);
        assert_eq!(app.conv_from_bottom, 0);
    }

    #[test]
    fn reject_resolves_the_prompt() {
        let mut app = App::demo(Lang::En, Depth::TrueColor);
        app.approve(false);
        assert!(app.turns.iter().any(|t| matches!(t, Turn::Resolved { yes: false })));
        assert!(!app.turns.iter().any(|t| matches!(t, Turn::Ask)));
    }

    #[test]
    fn submit_reanchors_to_bottom() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.conv_from_bottom = 9;
        app.input = "hola".into();
        app.submit();
        assert_eq!(app.conv_from_bottom, 0);
        assert!(app.input.is_empty());
    }

    #[test]
    fn page_up_clamps_at_top() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.conv_scroll_max.set(4);
        app.conv_from_bottom = 3;
        app.page_up();
        assert_eq!(app.conv_from_bottom, 4);
        app.page_up();
        assert_eq!(app.conv_from_bottom, 4, "no debe pasarse del principio");
        app.page_down();
        assert_eq!(app.conv_from_bottom, 1);
    }

    #[test]
    fn status_bar_fits_minimum_width() {
        use ratatui::{backend::TestBackend, Terminal};
        for (lang, synth, approve) in [(Lang::Es, "sintético", "aprobar"), (Lang::En, "synthetic", "approve")] {
            let app = App::demo(lang, Depth::TrueColor);
            let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
            term.draw(|f| app.render(f)).unwrap();
            let buf = term.backend().buffer();
            let last: String = (0..80).map(|x| buf[(x, 23)].symbol()).collect();
            assert!(last.contains(synth), "etiqueta sintética recortada: {last}");
            assert!(last.contains(approve), "hints de aprobación recortados: {last}");
        }
    }

    #[test]
    fn wide_status_names_scroll_keys() {
        use ratatui::{backend::TestBackend, Terminal};
        let app = App::demo(Lang::Es, Depth::TrueColor);
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| app.render(f)).unwrap();
        let buf = term.backend().buffer();
        let last: String = (0..120).map(|x| buf[(x, 39)].symbol()).collect();
        assert!(last.contains("Ctrl+J/K"), "el scroll debe nombrarse en terminal ancho: {last}");
    }

    #[test]
    fn input_lines_follow_newlines() {
        let p = Palette::new(Depth::TrueColor);
        assert_eq!(widgets::input_lines("", 0, &p).len(), 1);
        assert_eq!(widgets::input_lines("a\nb\nc", 5, &p).len(), 3);
    }

    #[test]
    fn user_turn_renders_multiline() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = "uno\ndos".into();
        app.submit();
        let s = strings(Lang::Es);
        let lines = app.transcript_lines(&s);
        let joined: Vec<String> = lines.iter()
            .map(|l| l.spans.iter().map(|sp| sp.content.as_ref()).collect::<String>())
            .collect();
        assert!(joined.iter().any(|t| t == "uno"));
        assert!(joined.iter().any(|t| t == "dos"));
    }

    #[test]
    fn input_area_grows_with_newlines() {
        use ratatui::{backend::TestBackend, Terminal};
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = "a\nb\nc\nd".into();
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        term.draw(|f| app.render(f)).unwrap();
        let buf = term.backend().buffer();
        // La última fila sigue siendo la status bar; el input ocupó varias filas.
        let status: String = (0..80).map(|x| buf[(x, 23)].symbol()).collect();
        assert!(status.contains("sintético"));
        let row_above: String = (0..80).map(|x| buf[(x, 22)].symbol()).collect();
        assert!(row_above.contains('d'), "la última línea del input debe verse: {row_above}");
    }

    fn app_with(input: &str, pos: usize) -> App {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = input.into();
        app.input_pos = pos;
        app
    }

    #[test]
    fn arrows_move_and_cross_lines() {
        let mut app = app_with("ab\ncd", 2); // fin de "ab"
        app.move_right(); // cruza al inicio de "cd"
        assert_eq!(app.input_pos, 3);
        app.move_left();
        assert_eq!(app.input_pos, 2);
        app.move_home();
        assert_eq!(app.input_pos, 0);
        app.move_end();
        assert_eq!(app.input_pos, 2);
    }

    #[test]
    fn vertical_motion_keeps_column_clamped() {
        let mut app = app_with("hola\nx\nmundo", 4); // col 4 en "hola"
        app.move_vertical(1); // "x" tiene largo 1 → col 1
        assert_eq!(app.input_pos, 6); // fin de "x"
        app.move_vertical(1); // "mundo" largo 5 → col 1
        assert_eq!(app.input_pos, 8);
        app.move_vertical(-1);
        assert_eq!(app.input_pos, 6);
        // La columna quedó clampeada a 1 en "x"; subir a "hola" aterriza en col 1.
        app.move_vertical(-1);
        assert_eq!(app.input_pos, 1);
        app.move_vertical(-1); // ya está arriba: no se mueve
        assert_eq!(app.input_pos, 1);
    }

    #[test]
    fn vertical_motion_works_from_end_of_text() {
        // Cursor al final del texto: debe subir sin necesidad de moverse a la izquierda.
        let mut app = app_with("uno\ndos", 7);
        app.move_vertical(-1); // línea 0, col 3 (fin de "uno")
        assert_eq!(app.input_pos, 3);
        app.move_vertical(1);
        assert_eq!(app.input_pos, 7);
        app.move_vertical(1); // ya está abajo: no se mueve
        assert_eq!(app.input_pos, 7);
    }

    #[test]
    fn vertical_motion_at_end_of_single_line_or_trailing_newline() {
        let mut app = app_with("solo", 4);
        app.move_vertical(-1); // una sola línea: no se mueve
        assert_eq!(app.input_pos, 4);

        let mut app = app_with("uno\n", 4); // última línea vacía
        app.move_vertical(-1); // col 0 en la línea anterior
        assert_eq!(app.input_pos, 0);
        app.move_vertical(1);
        assert_eq!(app.input_pos, 4);

        let mut app = app_with("", 0);
        app.move_vertical(-1);
        assert_eq!(app.input_pos, 0);
    }

    #[test]
    fn word_jump_and_delete_and_home_end() {
        let mut app = app_with("uno dos\n tres", 0);
        app.move_word(1);
        assert_eq!(app.input_pos, 3); // fin de "uno"
        app.move_word(1);
        assert_eq!(app.input_pos, 7); // fin de "dos"
        app.move_word(-1);
        assert_eq!(app.input_pos, 4); // inicio de "dos"
        app.move_end();
        assert_eq!(app.input_pos, 7);
        app.delete_forward(); // borra '\n' y fusiona
        assert_eq!(app.input, "uno dos tres");
        assert_eq!(app.input_pos, 7);
        app.move_home();
        assert_eq!(app.input_pos, 0);
    }

    #[test]
    fn insert_and_backspace_at_cursor() {
        let mut app = app_with("hola", 2);
        app.insert_char('X');
        assert_eq!(app.input, "hoXla");
        assert_eq!(app.input_pos, 3);
        app.delete_back();
        assert_eq!(app.input, "hola");
        assert_eq!(app.input_pos, 2);
        app.delete_forward();
        assert_eq!(app.input, "hoa");
        assert_eq!(app.input_pos, 2);
        app.insert_newline();
        assert_eq!(app.input, "ho\na");
        assert_eq!(app.input_pos, 3);
    }

    #[test]
    fn start_screen_fits_minimum_and_is_localized() {
        use ratatui::{backend::TestBackend, Terminal};
        let version = format!("v{}", env!("CARGO_PKG_VERSION"));
        for (lang, connect, no_provider, hints) in [
            (Lang::Es, "conecta un proveedor", "sin proveedor", "Ctrl+C salir · Enter demo"),
            (Lang::En, "connect a provider", "no provider", "Ctrl+C quit · Enter demo"),
        ] {
            let app = App::start(lang, Depth::TrueColor);
            let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
            term.draw(|f| app.render(f)).unwrap();
            let buf = term.backend().buffer();
            let mut text = String::new();
            for y in 0..24 {
                for x in 0..80 {
                    text.push_str(buf[(x, y)].symbol());
                }
                text.push('\n');
            }
            assert!(text.contains("A G E N T"), "falta wordmark: {text}");
            assert!(text.contains("2 7"), "falta 27: {text}");
            assert!(text.contains(connect), "falta frase: {text}");
            assert!(text.contains(no_provider), "falta estado: {text}");
            assert!(text.contains(&version), "falta versión: {text}");
            assert!(text.contains(hints), "faltan hints: {text}");
        }
    }

    #[test]
    fn start_screen_is_default_and_demo_stays_workspace() {
        assert_eq!(App::start(Lang::Es, Depth::TrueColor).screen, Screen::Start);
        assert_eq!(App::demo(Lang::Es, Depth::TrueColor).screen, Screen::Workspace);
    }

    #[test]
    fn submit_creates_empty_agent_turn_and_returns_text() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = "hola".into();
        assert_eq!(app.submit().as_deref(), Some("hola"));
        assert!(app.streaming);
        assert_eq!(app.stream_turn, Some(app.turns.len() - 1));
        assert!(matches!(app.turns.last(), Some(Turn::Agent(t)) if t.is_empty()));
        assert!(matches!(app.turns.iter().rev().nth(1), Some(Turn::User(t)) if t == "hola"));
    }

    #[test]
    fn agent_text_deltas_append_to_active_turn() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = "hola".into();
        app.submit();
        app.apply_agent_event(AgentEvent::Text("Hola".into()));
        app.apply_agent_event(AgentEvent::Text(" mundo".into()));
        assert!(matches!(app.turns.last(), Some(Turn::Agent(t)) if t == "Hola mundo"));
        app.apply_agent_event(AgentEvent::Done);
        assert!(!app.streaming);
        assert!(app.stream_turn.is_none());
    }

    #[test]
    fn submit_ignored_while_streaming() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = "uno".into();
        assert!(app.submit().is_some());
        app.input = "dos".into();
        assert!(app.submit().is_none());
        assert_eq!(app.input, "dos", "el input no se vacía si hay un stream activo");
    }

    #[test]
    fn agent_error_ends_stream_and_shows_message() {
        let mut app = App::demo(Lang::Es, Depth::TrueColor);
        app.input = "hola".into();
        app.submit();
        app.apply_agent_event(AgentEvent::Text("parcial".into()));
        app.apply_agent_event(AgentEvent::Error("sin red".into()));
        assert!(!app.streaming);
        assert!(app.stream_turn.is_none());
        assert!(matches!(app.turns.last(), Some(Turn::Agent(t)) if t.contains("sin red")));
    }

    #[test]
    fn cursor_rendered_at_position_not_only_at_end() {
        let p = Palette::new(Depth::TrueColor);
        let lines = widgets::input_lines("abc\ndef", 4, &p);
        // Renglón 1 ("def"), columna 0: "▌def"
        let row: String = lines[1].spans.iter().map(|s| s.content.as_ref()).collect();
        assert_eq!(row, "  ▌def");
        let lines = widgets::input_lines("abc\ndef", 6, &p);
        let row: String = lines[1].spans.iter().map(|s| s.content.as_ref()).collect();
        assert_eq!(row, "  de▌f");
    }
}
