//! Agent27 — sistema de estilo "Tinta de datos" (Tufte data-ink).
//!
//! Mundo visual asignado por el dado (seed:2d0ee3cc16a5788f): la pantalla como
//! página de datos de Tufte. Cada celda gana su lugar; la actividad del agente es
//! medición en vivo, no decoración. Rechaza el canon agent-CLI (vacío casi-negro
//! + un neón + chat en streaming).
//!
//! Dos disciplinas subidas desde challengers declinados:
//!   * character-goods  → lo inactivo se renderiza totalmente desaturado.
//!   * variable-font    → cada estado salta en un solo paso de redraw (sin tween),
//!                        y todo valor móvil lleva readout numérico en vivo.
//!
//! Escena física que fuerza el modo oscuro: el autor supervisa un agente sobre un
//! repo en su terminal Linux de escritorio, sesiones largas, luz ambiente baja,
//! leyendo código y diffs durante horas.

use ratatui::style::{Color, Modifier, Style};

/// Profundidad de color del terminal anfitrión. El estado nunca depende solo del
/// color: en `Mono` los roles se resuelven con glifos + peso (BOLD/REVERSED).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Depth {
    TrueColor,
    Ansi256,
    Mono,
}

impl Depth {
    /// Detecta una profundidad segura: `NO_COLOR` → Mono; si no,
    /// `COLORTERM=truecolor|24bit` → TrueColor; en cualquier otro caso
    /// (tmux/SSH, TERM sin garantía) → Ansi256 como piso seguro.
    pub fn detect() -> Self {
        if std::env::var_os("NO_COLOR").is_some() {
            return Depth::Mono;
        }
        match std::env::var("COLORTERM").as_deref() {
            Ok("truecolor") | Ok("24bit") => Depth::TrueColor,
            _ => Depth::Ansi256,
        }
    }
}

/// Token de color: triple truecolor + índice xterm-256 de respaldo.
#[derive(Debug, Clone, Copy)]
pub struct Token {
    pub rgb: (u8, u8, u8),
    pub idx: u8,
}

impl Token {
    pub const fn new(rgb: (u8, u8, u8), idx: u8) -> Self {
        Self { rgb, idx }
    }

    /// Resuelve el token a un `Color` según la profundidad del terminal.
    pub fn color(self, depth: Depth) -> Color {
        match depth {
            Depth::TrueColor => Color::Rgb(self.rgb.0, self.rgb.1, self.rgb.2),
            Depth::Ansi256 => Color::Indexed(self.idx),
            Depth::Mono => Color::Reset,
        }
    }
}

// --- Paleta del mundo -------------------------------------------------------
// Papel-pizarra oscuro, tinta clara, un acento de dato medido. Los colores de
// estado son medidos (desaturados), nunca neón: hacen trabajo semántico.

/// Fondo de papel-pizarra.
pub const GROUND: Token = Token::new((0x14, 0x17, 0x1a), 234);
/// Fondo de panel, un paso más claro que el papel.
pub const PANEL: Token = Token::new((0x19, 0x1d, 0x21), 235);
/// Tinta principal (cuerpo, datos).
pub const INK: Token = Token::new((0xe8, 0xe6, 0xe1), 255);
/// Secundario tintado desde el matiz del papel (nunca gris puro); ≥4.5:1.
pub const MUTED: Token = Token::new((0x9a, 0xa2, 0xab), 248);
/// Borde hairline.
pub const HAIRLINE: Token = Token::new((0x2a, 0x2f, 0x34), 237);
/// Acento de dato medido (rojo Tufte): onset, pendiente, error, curso. Único
/// acento del mundo (OWN-WORLD); el éxito se lee por glifo + palabra + peso.
pub const DATA: Token = Token::new((0xd8, 0x55, 0x3c), 167);
/// Tinte de selección / panel activo.
pub const SELECT: Token = Token::new((0x23, 0x28, 0x2d), 236);

/// La paleta semántica resuelta para una profundidad dada.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub depth: Depth,
}

impl Palette {
    pub fn new(depth: Depth) -> Self {
        Self { depth }
    }

    pub fn ground(&self) -> Color { GROUND.color(self.depth) }
    pub fn panel(&self) -> Color { PANEL.color(self.depth) }
    pub fn ink(&self) -> Color { INK.color(self.depth) }
    pub fn muted(&self) -> Color { MUTED.color(self.depth) }
    pub fn hairline(&self) -> Color { HAIRLINE.color(self.depth) }
    pub fn data(&self) -> Color { DATA.color(self.depth) }
    pub fn select(&self) -> Color { SELECT.color(self.depth) }

    /// Cuerpo / datos: tinta sobre papel.
    pub fn body(&self) -> Style { Style::default().fg(self.ink()).bg(self.ground()) }
    /// Secundario: tintado, nunca gris puro.
    pub fn secondary(&self) -> Style { Style::default().fg(self.muted()).bg(self.ground()) }
    /// Header de panel: caps en negrita (jerarquía por peso/case, no ornamento).
    pub fn header(&self) -> Style {
        Style::default().fg(self.ink()).bg(self.ground()).add_modifier(Modifier::BOLD)
    }
    /// Borde hairline.
    pub fn border(&self) -> Style { Style::default().fg(self.hairline()) }
    /// Dato / onset / pendiente / error / curso: el único acento medido.
    pub fn accent(&self) -> Style { Style::default().fg(self.data()) }
    /// Éxito: se lee por peso (negrita), no por un segundo matiz. El glifo ✓ y
    /// la palabra "listo" cargan el significado; el color no hace trabajo extra.
    pub fn success(&self) -> Style {
        Style::default().fg(self.ink()).add_modifier(Modifier::BOLD)
    }

    /// Estado inactivo: totalmente desaturado (disciplina character-goods).
    /// Desaturado = gris legible (no atenuado): el secundario tintado a pleno
    /// contraste. En Mono, donde no hay color, se distingue por peso (DIM).
    pub fn inactive(&self) -> Style {
        match self.depth {
            Depth::Mono => Style::default().add_modifier(Modifier::DIM),
            _ => Style::default().fg(self.muted()),
        }
    }

    /// Panel activo: tinte de selección + header en negrita.
    pub fn active_header(&self) -> Style {
        Style::default().fg(self.ink()).bg(self.select()).add_modifier(Modifier::BOLD)
    }

    /// Readout numérico en vivo (disciplina variable-font): cifras tabulares en
    /// negrita; el valor móvil nunca va solo, siempre acompañado de su unidad.
    pub fn readout(&self) -> Style {
        Style::default().fg(self.ink()).add_modifier(Modifier::BOLD)
    }
}

// --- Glifos nativos de terminal --------------------------------------------
// Vocabulario de iconos de la plataforma: marcas de estado funcionales y
// box-drawing. No emoji decorativo; cada glifo hace trabajo de estado.

/// Marca de estado OK.
pub const GLYPH_OK: &str = "✓";
/// Marca de espera / aprobación pendiente.
pub const GLYPH_PENDING: &str = "⏳";
/// Marca de error.
pub const GLYPH_ERR: &str = "✗";
/// Marca de panel activo / onset.
pub const GLYPH_ACTIVE: &str = "●";
/// Marca de onset (el cambio quedó encendido hasta ser visto).
pub const GLYPH_ONSET: &str = "▲";
/// Cursor de streaming (un solo paso por tick).
pub const GLYPH_STREAM: &str = "▌";
/// Prompt de la input line.
pub const GLYPH_PROMPT: &str = "›";

/// Etiquetas de estado bilingües, legibles sin color (glifo + palabra).
pub fn state_label(lang: Lang, kind: StateKind) -> &'static str {
    match (lang, kind) {
        (Lang::Es, StateKind::Ok) => "listo",
        (Lang::Es, StateKind::Pending) => "espera",
        (Lang::Es, StateKind::Error) => "error",
        (Lang::Es, StateKind::Running) => "curso",
        (Lang::En, StateKind::Ok) => "done",
        (Lang::En, StateKind::Pending) => "pending",
        (Lang::En, StateKind::Error) => "error",
        (Lang::En, StateKind::Running) => "running",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateKind { Ok, Pending, Error, Running }

impl StateKind {
    pub fn glyph(self) -> &'static str {
        match self {
            StateKind::Ok => GLYPH_OK,
            StateKind::Pending => GLYPH_PENDING,
            StateKind::Error => GLYPH_ERR,
            StateKind::Running => GLYPH_ACTIVE,
        }
    }
    pub fn style(self, p: &Palette) -> Style {
        match self {
            StateKind::Ok => p.success(),
            StateKind::Pending | StateKind::Error | StateKind::Running => p.accent(),
        }
    }
}

/// Idioma de la interfaz (bilingüe configurable).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang { Es, En }

impl Lang {
    pub fn parse(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "en" | "english" => Lang::En,
            _ => Lang::Es,
        }
    }
    pub fn code(self) -> &'static str {
        match self { Lang::Es => "ES", Lang::En => "EN" }
    }
}