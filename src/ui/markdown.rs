use colored::Colorize;

use crate::engine::downloader::VideoInfo;
use crate::ui::card::wrap_text;
use crate::ui::progress::format_eta;
use crate::ui::text::{sanitize_display, strip_ansi, truncate_display};
use crate::ui::theme::{ColorLevel, ThemeMode, style_cyan_to_green};

pub fn style_neon_accent(text: &str, color: ColorLevel) -> String {
    match color {
        ColorLevel::TrueColor => format!("\x1b[38;2;0;229;255m{}\x1b[0m", text),
        ColorLevel::Ansi256 => format!("\x1b[38;5;45m{}\x1b[0m", text),
        ColorLevel::Ansi16 => text.cyan().to_string(),
        ColorLevel::None => text.to_string(),
    }
}

fn style_neon_heading(text: &str, level: usize, color: ColorLevel) -> String {
    let ratio = match level {
        1 => 0.15,
        2 => 0.45,
        _ => 0.75,
    };
    let styled = style_cyan_to_green(text, ratio, color);
    match color {
        ColorLevel::None => styled,
        _ => format!("\x1b[1m{}\x1b[0m", styled),
    }
}

fn style_inline_code(text: &str, color: ColorLevel) -> String {
    match color {
        ColorLevel::TrueColor => format!("\x1b[38;2;130;255;190m{}\x1b[0m", text),
        ColorLevel::Ansi256 => format!("\x1b[38;5;121m{}\x1b[0m", text),
        ColorLevel::Ansi16 => text.bright_cyan().to_string(),
        ColorLevel::None => format!("`{}`", text),
    }
}

fn style_muted(text: &str, color: ColorLevel) -> String {
    match color {
        ColorLevel::TrueColor => format!("\x1b[38;2;135;150;170m{}\x1b[0m", text),
        ColorLevel::Ansi256 => format!("\x1b[38;5;245m{}\x1b[0m", text),
        ColorLevel::Ansi16 => text.dimmed().to_string(),
        ColorLevel::None => text.to_string(),
    }
}

/// Renders a horizontal rule spanning `width` columns with a 4-color neon gradient.
pub fn render_neon_rule(width: usize, theme: &ThemeMode, color: ColorLevel) -> String {
    let w = width.max(1);
    let ch = match theme {
        ThemeMode::Unicode => '─',
        ThemeMode::Ascii => '-',
    };
    if color == ColorLevel::None {
        return std::iter::repeat_n(ch, w).collect();
    }

    // 4-stop neon palette: Cyan -> Sky Blue -> Violet -> Emerald
    const STOPS_RGB: [(u8, u8, u8); 4] = [
        (0, 229, 255),
        (59, 130, 246),
        (168, 85, 247),
        (16, 235, 160),
    ];
    const STOPS_256: [u8; 4] = [45, 39, 135, 48];

    let mut out = String::with_capacity(w * 20);
    let denom = (w.saturating_sub(1)).max(1) as f64;
    for i in 0..w {
        let t = (i as f64 / denom) * 3.0;
        let seg = (t.floor() as usize).min(2);
        let frac = t - (seg as f64);

        match color {
            ColorLevel::TrueColor => {
                let (r0, g0, b0) = STOPS_RGB[seg];
                let (r1, g1, b1) = STOPS_RGB[seg + 1];
                let r = (r0 as f64 + (r1 as f64 - r0 as f64) * frac).round() as u8;
                let g = (g0 as f64 + (g1 as f64 - g0 as f64) * frac).round() as u8;
                let b = (b0 as f64 + (b1 as f64 - b0 as f64) * frac).round() as u8;
                out.push_str(&format!("\x1b[38;2;{};{};{}m{}", r, g, b, ch));
            }
            ColorLevel::Ansi256 => {
                let idx = ((i * 4) / w).min(3);
                out.push_str(&format!("\x1b[38;5;{}m{}", STOPS_256[idx], ch));
            }
            ColorLevel::Ansi16 => {
                let idx = ((i * 4) / w).min(3);
                let s = ch.to_string();
                let styled = match idx {
                    0 => s.cyan(),
                    1 => s.blue(),
                    2 => s.magenta(),
                    _ => s.green(),
                };
                out.push_str(&styled.to_string());
            }
            ColorLevel::None => unreachable!(),
        }
    }
    if matches!(color, ColorLevel::TrueColor | ColorLevel::Ansi256) {
        out.push_str("\x1b[0m");
    }
    out
}

/// Renders text with a left-to-right running 4-color neon shimmer wave.
pub fn render_shimmer_text(text: &str, tick: u64, color: ColorLevel) -> String {
    if color == ColorLevel::None || text.is_empty() {
        return text.to_string();
    }

    const STOPS_RGB: [(u8, u8, u8); 4] = [
        (0, 229, 255),
        (59, 130, 246),
        (168, 85, 247),
        (16, 235, 160),
    ];
    const STOPS_256: [u8; 4] = [45, 39, 135, 48];

    let chars: Vec<char> = text.chars().collect();
    let len = chars.len().max(1);
    let offset = (tick as usize) % (len + 8);
    let mut out = String::with_capacity(text.len() * 20);

    for (i, &ch) in chars.iter().enumerate() {
        // Shift phase left-to-right as `tick` advances.
        let shifted = (i + len + 8).saturating_sub(offset) % 16;
        let t = (shifted as f64 / 15.0) * 3.0;
        let seg = (t.floor() as usize).min(2);
        let frac = t - (seg as f64);

        match color {
            ColorLevel::TrueColor => {
                let (r0, g0, b0) = STOPS_RGB[seg];
                let (r1, g1, b1) = STOPS_RGB[seg + 1];
                let r = (r0 as f64 + (r1 as f64 - r0 as f64) * frac).round() as u8;
                let g = (g0 as f64 + (g1 as f64 - g0 as f64) * frac).round() as u8;
                let b = (b0 as f64 + (b1 as f64 - b0 as f64) * frac).round() as u8;
                out.push_str(&format!("\x1b[38;2;{};{};{}m{}", r, g, b, ch));
            }
            ColorLevel::Ansi256 => {
                let idx = (shifted / 4).min(3);
                out.push_str(&format!("\x1b[38;5;{}m{}", STOPS_256[idx], ch));
            }
            ColorLevel::Ansi16 => {
                let idx = (shifted / 4).min(3);
                let s = ch.to_string();
                let styled = match idx {
                    0 => s.cyan(),
                    1 => s.blue(),
                    2 => s.magenta(),
                    _ => s.green(),
                };
                out.push_str(&styled.to_string());
            }
            ColorLevel::None => unreachable!(),
        }
    }
    if matches!(color, ColorLevel::TrueColor | ColorLevel::Ansi256) {
        out.push_str("\x1b[0m");
    }
    out
}

/// Renders a single frame of a left-to-right animated sweep bar for wait/loading states.
pub fn render_sweep_bar(width: usize, tick: u64, theme: &ThemeMode, color: ColorLevel) -> String {
    let w = width.max(8);
    let sweep_len = match theme {
        ThemeMode::Unicode => 6.min(w),
        ThemeMode::Ascii => 4.min(w),
    };
    let (track_ch, sweep_ch) = match theme {
        ThemeMode::Unicode => ('─', '━'),
        ThemeMode::Ascii => ('-', '='),
    };
    let pos = (tick as usize) % (w + sweep_len);

    let mut out = String::with_capacity(w * 16);
    for i in 0..w {
        let in_sweep = i + sweep_len > pos && i <= pos;
        if in_sweep {
            let ratio = ((i + sweep_len).saturating_sub(pos)) as f64 / (sweep_len as f64);
            out.push_str(&style_cyan_to_green(sweep_ch, ratio, color));
        } else {
            match color {
                ColorLevel::None => out.push(track_ch),
                _ => out.push_str(&track_ch.to_string().bright_black().to_string()),
            }
        }
    }
    out
}

/// Applies lightweight inline markdown formatting (`**bold**`, `` `code` ``) for terminal display.
fn render_inline_markdown(line: &str, color: ColorLevel) -> String {
    let mut out = String::with_capacity(line.len());
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            if let Some(end_rel) = chars[i + 2..].windows(2).position(|w| w == ['*', '*']) {
                let inner: String = chars[i + 2..i + 2 + end_rel].iter().collect();
                if color == ColorLevel::None {
                    out.push_str(&inner);
                } else {
                    out.push_str(&inner.bold().to_string());
                }
                i += 2 + end_rel + 2;
                continue;
            }
        } else if chars[i] == '`'
            && let Some(end_rel) = chars[i + 1..].iter().position(|&c| c == '`')
        {
            let inner: String = chars[i + 1..i + 1 + end_rel].iter().collect();
            out.push_str(&style_inline_code(&inner, color));
            i += 1 + end_rel + 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }

    out
}

/// Renders markdown text into clean, wrapped ANSI-styled terminal output.
pub fn render_markdown(
    input: &str,
    theme: &ThemeMode,
    color: ColorLevel,
    max_width: usize,
) -> String {
    let safe_width = max_width.max(24);
    let bar = match theme {
        ThemeMode::Unicode => "▌",
        ThemeMode::Ascii => "|",
    };
    let bullet = match theme {
        ThemeMode::Unicode => "•",
        ThemeMode::Ascii => "-",
    };

    let mut out_lines = Vec::new();
    let mut in_code_block = false;

    for raw_line in input.lines() {
        let stripped = strip_ansi(raw_line);
        let trimmed_raw = stripped.trim();

        if trimmed_raw.starts_with("```") {
            in_code_block = !in_code_block;
            continue;
        }

        if in_code_block {
            let clean_code: String = stripped
                .chars()
                .filter_map(|c| match c {
                    '\t' => Some(' '),
                    '\r' => None,
                    _ if !c.is_control() => Some(c),
                    _ => None,
                })
                .collect();
            if clean_code.is_empty() {
                out_lines.push(String::new());
                continue;
            }
            let code_w = safe_width.saturating_sub(4).max(1);
            let chars: Vec<char> = clean_code.chars().collect();
            for chunk in chars.chunks(code_w) {
                let slice: String = chunk.iter().collect();
                if color == ColorLevel::None {
                    out_lines.push(format!("  {}", slice));
                } else {
                    out_lines.push(format!("  {}", style_inline_code(&slice, color)));
                }
            }
            continue;
        }

        let clean = sanitize_display(raw_line);
        let trimmed = clean.trim();

        if trimmed.is_empty() {
            if out_lines.last().is_some_and(|l: &String| !l.is_empty()) {
                out_lines.push(String::new());
            }
            continue;
        }

        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            out_lines.push(render_neon_rule(safe_width.min(64), theme, color));
            continue;
        }

        if let Some(rest) = trimmed
            .strip_prefix("### ")
            .or_else(|| trimmed.strip_prefix("## "))
            .or_else(|| trimmed.strip_prefix("# "))
        {
            let level = if trimmed.starts_with("### ") {
                3
            } else if trimmed.starts_with("## ") {
                2
            } else {
                1
            };
            if out_lines.last().is_some_and(|l: &String| !l.is_empty()) {
                out_lines.push(String::new());
            }
            let prefix = style_neon_accent(bar, color);
            for wrapped in wrap_text(rest.trim(), safe_width.saturating_sub(4)) {
                out_lines.push(format!(
                    "{} {}",
                    prefix,
                    style_neon_heading(&wrapped, level, color)
                ));
            }
            continue;
        }

        if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            let b = style_neon_accent(bullet, color);
            let wrapped_lines = wrap_text(rest.trim(), safe_width.saturating_sub(4));
            for (idx, wrapped) in wrapped_lines.iter().enumerate() {
                let rendered = render_inline_markdown(wrapped, color);
                if idx == 0 {
                    out_lines.push(format!("  {} {}", b, rendered));
                } else {
                    out_lines.push(format!("    {}", rendered));
                }
            }
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("> ") {
            let quote_bar = style_muted(bar, color);
            for wrapped in wrap_text(rest.trim(), safe_width.saturating_sub(4)) {
                out_lines.push(format!("  {} {}", quote_bar, style_muted(&wrapped, color)));
            }
            continue;
        }

        for wrapped in wrap_text(trimmed, safe_width) {
            out_lines.push(render_inline_markdown(&wrapped, color));
        }
    }

    while out_lines.last().is_some_and(|l| l.is_empty()) {
        out_lines.pop();
    }

    out_lines.join("\n")
}

/// Renders a clean, spaced section header with a neon accent bar.
pub fn render_section_header(
    title: &str,
    subtitle: Option<&str>,
    theme: &ThemeMode,
    color: ColorLevel,
    term_width: usize,
) -> String {
    let safe_w = term_width.saturating_sub(2).max(1);
    let bar = match theme {
        ThemeMode::Unicode => "▌",
        ThemeMode::Ascii => "|",
    };
    let clean_title = sanitize_display(title);
    let sep = match theme {
        ThemeMode::Unicode => "·",
        ThemeMode::Ascii => "-",
    };
    let header = match subtitle {
        Some(sub) if !sub.trim().is_empty() => {
            let clean_sub = sanitize_display(sub);
            format!(
                "{} {} {}",
                style_neon_accent(bar, color),
                style_neon_heading(&clean_title, 1, color),
                style_muted(&format!("{} {}", sep, clean_sub), color)
            )
        }
        _ => format!(
            "{} {}",
            style_neon_accent(bar, color),
            style_neon_heading(&clean_title, 1, color)
        ),
    };
    truncate_display(&header, safe_w)
}

/// Renders a clean, minimal media summary block with optional expanded description.
pub fn render_media_summary(
    info: &VideoInfo,
    show_desc: bool,
    theme: &ThemeMode,
    color: ColorLevel,
    term_width: usize,
) -> String {
    let safe_w = term_width.saturating_sub(4).clamp(1, 88);
    let mut lines = Vec::new();

    let dur_str = info.duration.map(|d| format_eta(Some(d.max(0.0) as u64)));

    let mut meta_parts = Vec::new();
    if let Some(up) = info.uploader.as_deref().filter(|s| !s.trim().is_empty()) {
        meta_parts.push(sanitize_display(up));
    }
    if let Some(dur) = dur_str {
        meta_parts.push(dur);
    }
    meta_parts.push(format!("{} formats", info.formats.len()));

    lines.push(render_section_header(
        &info.title,
        Some(&meta_parts.join(" | ")),
        theme,
        color,
        term_width,
    ));

    if let Some(desc) = info.description.as_deref().filter(|s| !s.trim().is_empty()) {
        if show_desc {
            lines.push(String::new());
            lines.push(render_markdown(desc, theme, color, safe_w));
        } else {
            lines.push(format!(
                "  {}",
                style_muted(
                    "Description hidden (pass --show-desc or type 'desc' in shell to view)",
                    color
                )
            ));
        }
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_shimmer_text_modes() {
        let plain = render_shimmer_text("Fetching...", 2, ColorLevel::None);
        assert_eq!(plain, "Fetching...");
        assert!(!plain.contains('\x1b'));

        let neon = render_shimmer_text("Fetching...", 3, ColorLevel::TrueColor);
        assert!(neon.contains("\x1b[38;2;"));
        assert!(neon.ends_with("\x1b[0m"));
    }

    #[test]
    fn test_render_sweep_bar_ascii_and_unicode() {
        let asc = render_sweep_bar(12, 3, &ThemeMode::Ascii, ColorLevel::None);
        assert_eq!(asc.len(), 12);
        assert!(asc.contains('='));

        let uni = render_sweep_bar(16, 4, &ThemeMode::Unicode, ColorLevel::TrueColor);
        assert!(uni.contains('\x1b'));
        assert!(uni.contains('━'));
    }

    #[test]
    fn test_render_neon_rule_width_and_modes() {
        let plain = render_neon_rule(20, &ThemeMode::Ascii, ColorLevel::None);
        assert_eq!(plain, "--------------------");
        assert!(!plain.contains('\x1b'));

        let neon = render_neon_rule(24, &ThemeMode::Unicode, ColorLevel::TrueColor);
        assert!(neon.contains("\x1b[38;2;0;229;255m"));
        assert!(neon.contains("\x1b[38;2;16;235;160m"));
        assert!(neon.ends_with("\x1b[0m"));
    }

    #[test]
    fn test_render_markdown_plain_mode_no_ansi() {
        let md = "# Title\n\n- **Bold** item with `code`\n\n> Quoted note\n---";
        let rendered = render_markdown(md, &ThemeMode::Ascii, ColorLevel::None, 60);
        assert!(!rendered.contains('\x1b'));
        assert!(rendered.contains("| Title"));
        assert!(rendered.contains("- Bold item with `code`"));
        assert!(rendered.contains("| Quoted note"));
    }

    #[test]
    fn test_render_markdown_truecolor_neon() {
        let md = "## Section\n- `dwdr` ready";
        let rendered = render_markdown(md, &ThemeMode::Unicode, ColorLevel::TrueColor, 80);
        assert!(rendered.contains('\x1b'));
        assert!(rendered.contains("▌"));
        assert!(rendered.contains("•"));
    }

    #[test]
    fn test_render_media_summary_hides_desc_by_default() {
        let info = VideoInfo {
            title: "Sample Video".to_string(),
            duration: Some(125.0),
            uploader: Some("Channel".to_string()),
            description: Some("Full video description line".to_string()),
            formats: Vec::new(),
        };
        let hidden = render_media_summary(&info, false, &ThemeMode::Unicode, ColorLevel::None, 80);
        assert!(hidden.contains("Sample Video"));
        assert!(hidden.contains("Channel | 02:05 | 0 formats"));
        assert!(hidden.contains("Description hidden"));
        assert!(!hidden.contains("Full video description line"));

        let shown = render_media_summary(&info, true, &ThemeMode::Unicode, ColorLevel::None, 80);
        assert!(shown.contains("Full video description line"));
    }
}
