//! Estado de la pantalla principal y composición del shell multi-panel.
//! Los datos de demostración son sintéticos y se etiquetan como tales.
//!
//! Data-ink: cada panel hace un trabajo distinto. La conversación es la
//! transcripción (eventos con su archivo/comando) + el diff que se aprueba;
//! la actividad es el agregado por herramienta + la sparkline de token/s; el
//! estado es la latencia + los campos no redundantes. Nada se espeja.

use crate::theme::{Depth, Lang, Palette, StateKind};
use crate::widgets::{self, DiffKind};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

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
}

/// Una entrada del log de actividad (se agrega por herramienta al mostrar).
#[derive(Clone)]
pub struct Tool {
    pub name: &'static str,
    pub state: StateKind,
}

/// Textos de interfaz bilingües.
pub struct Strings {
    pub conversation: &'static str,
    pub activity: &'static str,
    pub state: &'static str,
    pub synthetic: &'static str,
    pub hints: &'static str,
    pub approve: &'static str,
    pub model: &'static str,
    pub diff: &'static str,
    pub branch: &'static str,
    pub approvals: &'static str,
    pub sent: &'static str,
}

pub fn strings(lang: Lang) -> Strings {
    match lang {
        Lang::Es => Strings {
            conversation: "Conversación",
            activity: "Actividad",
            state: "Estado",
            synthetic: "sintético",
            hints: "Ctrl+C salir · Tab panel · y/n aprobar",
            approve: "¿Aplico el diff?",
            model: "modelo",
            diff: "diff",
            branch: "branch",
            approvals: "aprobaciones",
            sent: "enviado",
        },
        Lang::En => Strings {
            conversation: "Conversation",
            activity: "Activity",
            state: "State",
            synthetic: "synthetic",
            hints: "Ctrl+C quit · Tab panel · y/n approve",
            approve: "Apply the diff?",
            model: "model",
            diff: "diff",
            branch: "branch",
            approvals: "approvals",
            sent: "sent",
        },
    }
}

pub struct App {
    pub lang: Lang,
    pub palette: Palette,
    pub focus: Focus,
    pub input: String,
    pub pending: usize,
    pub tick: usize,
    /// Desplazamiento de la conversación desde el fondo (0 = anclado al fondo,
    /// lo más reciente y el diff visible). PageUp/PageDown lo mueven.
    pub conv_from_bottom: u16,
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
    /// Demo sintética: el agente propone un theme module y espera aprobación.
    pub fn demo(lang: Lang, depth: Depth) -> Self {
        Self {
            lang,
            palette: Palette::new(depth),
            focus: Focus::Conversation,
            input: String::new(),
            pending: 1,
            tick: 0,
            conv_from_bottom: 0,
            turns: vec![
                Turn::User("agregá un theme module con tokens de color y fallback 256".into()),
                Turn::Agent("Creo src/theme.rs con la paleta semántica. Leo el manifest y propongo el diff…".into()),
                Turn::Tool { name: "read_file", object: "Cargo.toml".into(), detail: "18ms".into(), state: StateKind::Ok },
                Turn::Tool { name: "edit", object: "src/theme.rs".into(), detail: "+42 −0".into(), state: StateKind::Pending },
                Turn::Tool { name: "cargo check", object: ".".into(), detail: "0 warnings".into(), state: StateKind::Ok },
                Turn::Agent("El token accent cae a 256 colores con el mismo rol semántico.".into()),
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

    /// Aprobar/rechazar el diff pendiente: un solo paso de redraw, sin tween.
    pub fn approve(&mut self, yes: bool) {
        for t in &mut self.turns {
            if let Turn::Tool { state, detail, .. } = t {
                if *state == StateKind::Pending {
                    *state = if yes { StateKind::Ok } else { StateKind::Error };
                    *detail = if yes { "aplicado".into() } else { "rechazado".into() };
                }
            }
        }
        for t in &mut self.activity {
            if t.state == StateKind::Pending {
                t.state = if yes { StateKind::Ok } else { StateKind::Error };
            }
        }
        self.pending = self.pending.saturating_sub(1);
    }

    /// Enter envía el texto compuesto como un turno nuevo del usuario.
    pub fn submit(&mut self) {
        if self.input.trim().is_empty() {
            return;
        }
        let text = std::mem::take(&mut self.input);
        let ack = strings(self.lang).sent;
        self.turns.push(Turn::User(text));
        self.turns.push(Turn::Agent(format!("{ack}…")));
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
        let who = |t: &str| Line::from(Span::styled(t.to_string(), p.secondary()));
        let mut lines = Vec::new();
        for turn in &self.turns {
            match turn {
                Turn::User(text) => {
                    lines.push(who("VOS · 21:04"));
                    lines.push(Line::from(Span::styled(text.clone(), p.body())));
                    lines.push(Line::from(""));
                }
                Turn::Agent(text) => {
                    lines.push(who("AGENT27"));
                    lines.push(Line::from(Span::styled(text.clone(), p.body())));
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
                        Span::styled("[y/n]", p.accent()),
                        Span::styled(format!(" {}", crate::theme::GLYPH_STREAM), p.accent()),
                    ]));
                }
            }
        }
        lines
    }

    fn diff_lines(&self, width: u16) -> Vec<Line<'static>> {
        let p = &self.palette;
        let bar_w = width.saturating_sub(28).clamp(6, 40);
        let scale = self.diff_files.iter().map(|(_, a, r)| a + r).max().unwrap_or(1);
        let mut lines = vec![Line::from(Span::styled("DIFF PROPUESTO", p.header()))];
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
        let p = &self.palette;
        let s = strings(self.lang);
        let area = frame.area();
        let rows = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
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
            let pos = total.saturating_sub(vp).saturating_sub(self.conv_from_bottom as usize);
            frame.render_widget(para.scroll((pos as u16, 0)), prose);
            frame.render_widget(Paragraph::new(self.diff_lines(cols[1].width)), cols[1]);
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
            content.extend(self.diff_lines(cap));
            let para = widgets::conversation(content, p);
            let total = para.line_count(cap);
            let vp = capped.height as usize;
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

        frame.render_widget(Paragraph::new(widgets::input_line(&self.input, p)), rows[2]);
        frame.render_widget(
            Paragraph::new(widgets::status_bar(
                self.branch, self.diffstat, &format!("{}×{}", area.width, area.height),
                self.lang, s.synthetic, s.hints, p,
            )),
            rows[3],
        );
    }
}