//! Componentes del mundo "Tinta de datos". Cada átomo se construye en el
//! vocabulario del mundo: borde hairline, header en caps, cifras tabulares,
//! sparkline como firma, lo inactivo desaturado. Nada de stock sin vestir.

use crate::theme::{Lang, Palette, GLYPH_ACTIVE, GLYPH_ONSET, GLYPH_PROMPT};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::symbols;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Sparkline, SparklineBar};

/// Panel del mundo: borde hairline + header en caps tracked. El panel activo
/// lleva marca ● y tinte de selección; el inactivo va desaturado.
pub fn panel(title: &str, active: bool, p: &Palette) -> Block<'static> {
    let header_style = if active { p.active_header() } else { p.inactive() };
    let mark = if active { format!("{GLYPH_ACTIVE} ") } else { String::new() };
    let title = format!(" {mark}{} ", title.to_uppercase());
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(if active { p.border() } else { p.inactive() })
        .title(Line::from(Span::styled(title, header_style)))
        .style(Style::default().bg(p.panel()))
}

/// La firma del mundo: sparkline de bloques con el onset marcado. Las barras
/// desde `onset` van en el acento de dato (el cambio quedó encendido); el resto
/// en secundario. Lleva siempre su readout numérico en vivo al lado.
pub fn sparkline(data: &[u64], onset: usize, p: &Palette, active: bool) -> Sparkline<'static> {
    let bars: Vec<SparklineBar> = data
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let style = if !active {
                p.inactive()
            } else if i >= onset {
                p.accent()
            } else {
                p.secondary()
            };
            SparklineBar::from(v).style(Some(style))
        })
        .collect();
    Sparkline::default()
        .data(bars)
        .bar_set(symbols::bar::NINE_LEVELS)
        .style(if active { p.secondary() } else { p.inactive() })
}

/// Campo de estado: clave en secundario caps + valor tabular. Par clave/valor
/// alineado por columnas (data-ink: cada celda gana su lugar).
pub fn state_field(key: &str, value: &str, p: &Palette) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{key:<12} "), p.secondary()),
        Span::styled(value.to_string(), p.body()),
    ])
}

/// Barra superior: wordmark en negrita + repo + modelo + sesión + readout vivo.
pub fn top_bar(
    repo: &str,
    model: &str,
    session: &str,
    tokens: &str,
    latency: &str,
    p: &Palette,
) -> Line<'static> {
    Line::from(vec![
        Span::styled("AGENT27", p.header()),
        Span::styled(format!("  {repo} · {model} · {session}"), p.secondary()),
        Span::styled(format!("   tok {tokens} · {latency}"), p.readout()),
    ])
}

/// Barra de estado inferior: branch + diffstat + tamaño + idioma + etiqueta
/// sintética (nunca se recorta en 80 columnas) + key hints.
pub fn status_bar(
    branch: &str,
    diffstat: &str,
    size: &str,
    lang: Lang,
    synthetic: &str,
    hints: &str,
    p: &Palette,
) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{branch} · {diffstat} · {size} · {} · {synthetic}", lang.code()),
            p.secondary(),
        ),
        Span::styled(format!("   {hints}"), p.inactive()),
    ])
}

/// Input multilínea: prompt › en la primera línea, continuación alineada con dos
/// espacios, cursor ▌ en la posición real `pos` (índice de carácter sobre todo
/// el texto, saltando los `\n` como fin de línea). Cada `\n` del texto es un
/// renglón; los espacios y las líneas en blanco se preservan tal cual.
pub fn input_lines(text: &str, pos: usize, p: &Palette) -> Vec<Line<'static>> {
    let parts: Vec<&str> = text.split('\n').collect();
    // ¿En qué renglón (0-based) cae el cursor? Contando `\n` hasta `pos`.
    let cursor_line = text.chars().take(pos).filter(|&c| c == '\n').count();
    // Columna dentro de ese renglón: pos menos el inicio de su línea (tras el
    // último `\n` anterior al cursor).
    let line_start: usize = text.chars().take(pos).enumerate()
        .filter_map(|(i, c)| (c == '\n').then_some(i + 1))
        .last().unwrap_or(0);
    let col = pos - line_start;
    parts.iter().enumerate().map(|(i, part)| {
        let prefix = if i == 0 { format!("{GLYPH_PROMPT} ") } else { "  ".to_string() };
        let prefix_style = if i == 0 { p.accent() } else { p.secondary() };
        let mut spans = vec![
            Span::styled(prefix, prefix_style),
        ];
        if i == cursor_line {
            let before: String = part.chars().take(col).collect();
            let after: String = part.chars().skip(col).collect();
            if !before.is_empty() {
                spans.push(Span::styled(before, p.body()));
            }
            spans.push(Span::styled("▌".to_string(), p.accent()));
            if !after.is_empty() {
                spans.push(Span::styled(after, p.body()));
            }
        } else {
            spans.push(Span::styled(part.to_string(), p.body()));
        }
        Line::from(spans)
    }).collect()
}

/// Divide un área en el grid del mundo: conversación a la izquierda (dos filas),
/// actividad arriba a la derecha, estado abajo a la derecha. Devuelve las tres
/// áreas. Responsive: en terminales angostas la columna derecha se apila.
pub fn work_areas(area: Rect) -> [Rect; 3] {
    if area.width >= 78 {
        let cols = Layout::horizontal([Constraint::Min(40), Constraint::Length(38)]).split(area);
        let right = Layout::vertical([Constraint::Percentage(52), Constraint::Percentage(48)])
            .split(cols[1]);
        [cols[0], right[0], right[1]]
    } else {
        // Terminal angosta: conversación arriba, actividad y estado apilados abajo.
        let rows = Layout::vertical([Constraint::Percentage(55), Constraint::Percentage(45)])
            .split(area);
        let bottom = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(rows[1]);
        [rows[0], bottom[0], bottom[1]]
    }
}

/// Párrafo de conversación con el cursor de streaming al final del último mensaje.
pub fn conversation(lines: Vec<Line<'static>>, p: &Palette) -> Paragraph<'static> {
    Paragraph::new(lines).style(p.body()).wrap(ratatui::widgets::Wrap { trim: false })
}

/// El diff como gráfico de datos: range-frame de Tufte por archivo. Todas las
/// barras comparten una escala global (`scale` = mayor churn entre archivos),
/// así la longitud codifica MAGNITUD, no composición: +42 se ve mucho más largo
/// que +1. Adiciones en secundario (dato neutro), eliminaciones en el acento
/// medido; toda cantidad no nula dibuja al menos un bloque. Es el objeto que se
/// aprueba con y/n.
pub fn diffstat(file: &str, added: u64, removed: u64, width: u16, scale: u64, p: &Palette) -> Line<'static> {
    let scale = scale.max(1);
    let blocks = |n: u64| if n == 0 { 0 } else { ((n * width as u64) / scale).max(1) as usize };
    let add_w = blocks(added);
    let rem_w = blocks(removed);
    Line::from(vec![
        Span::styled(format!("{file:<14}"), p.body()),
        Span::styled(format!("+{added:<3} "), p.success()),
        Span::styled("▕", p.secondary()),
        Span::styled("█".repeat(add_w), p.secondary()),
        Span::styled("█".repeat(rem_w), p.accent()),
        Span::styled("▏", p.secondary()),
        Span::styled(format!(" −{removed}"), p.accent()),
    ])
}

/// Tipo de línea de un diff unificado.
#[derive(Clone, Copy)]
pub enum DiffKind { Header, Add, Del, Ctx }

/// Snippet de diff unificado: el cambio real que espera aprobación. Adiciones
/// en tinta, eliminaciones en el acento, contexto y cabecera en secundario.
pub fn diff_snippet(rows: &[(DiffKind, &str)], p: &Palette) -> Vec<Line<'static>> {
    rows.iter().map(|(kind, text)| {
        let (prefix, style) = match kind {
            DiffKind::Header => ("", p.secondary()),
            DiffKind::Add => ("+", p.body()),
            DiffKind::Del => ("-", p.accent()),
            DiffKind::Ctx => (" ", p.secondary()),
        };
        Line::from(Span::styled(format!("{prefix}{text}"), style))
    }).collect()
}

/// Onset + readout en una línea: ▲ + hora + valor móvil en negrita + unidad.
/// Paridad con la sparkline de token/s (disciplina variable-font).
pub fn onset_readout(time: &str, value: &str, unit: &str, p: &Palette) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{GLYPH_ONSET} "), p.accent()),
        Span::styled(format!("{time} · "), p.secondary()),
        Span::styled(value.to_string(), p.readout()),
        Span::styled(format!(" {unit}"), p.secondary()),
    ])
}