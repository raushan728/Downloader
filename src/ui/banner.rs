use colored::Colorize;
use unicode_width::UnicodeWidthStr;

use crate::ui::markdown::render_neon_rule;
use crate::ui::theme::{ColorLevel, ThemeMode, box_chars, style_cyan_to_green};

/// Renders a startup banner for interactive REPL shell.
pub fn render_banner(theme: &ThemeMode, color: ColorLevel, quiet: bool) -> String {
    if quiet {
        return String::new();
    }

    let b = box_chars(theme);
    let inner_width: usize = 51;

    let dash = match theme {
        ThemeMode::Unicode => "—",
        ThemeMode::Ascii => "-",
    };
    let title_plain = format!(
        "  DWDR v{} {} Terminal Media Downloader",
        env!("CARGO_PKG_VERSION"),
        dash
    );
    let hint_plain = "  Type a URL to start, 'help' for commands";

    let pad1 = inner_width.saturating_sub(title_plain.width());
    let pad2 = inner_width.saturating_sub(hint_plain.width());

    if color == ColorLevel::None {
        let h_line = b.h.repeat(inner_width);
        let top = format!("{}{}{}", b.tl, h_line, b.tr);
        let mid1 = format!("{}{}{}{}", b.v, title_plain, " ".repeat(pad1), b.v);
        let mid2 = format!("{}{}{}{}", b.v, hint_plain, " ".repeat(pad2), b.v);
        let bot = format!("{}{}{}", b.bl, h_line, b.br);
        return format!("{}\n{}\n{}\n{}", top, mid1, mid2, bot);
    }

    let h_grad = render_neon_rule(inner_width, theme, color);
    let left_top = style_cyan_to_green(b.tl, 0.0, color);
    let right_top = style_cyan_to_green(b.tr, 1.0, color);
    let left_bot = style_cyan_to_green(b.bl, 0.0, color);
    let right_bot = style_cyan_to_green(b.br, 1.0, color);
    let v_left = style_cyan_to_green(b.v, 0.0, color);
    let v_right = style_cyan_to_green(b.v, 1.0, color);

    let brand = match color {
        ColorLevel::TrueColor => "\x1b[1;38;2;0;229;255mDWDR\x1b[0m".to_string(),
        _ => "DWDR".bright_cyan().bold().to_string(),
    };
    let version = match color {
        ColorLevel::TrueColor => {
            format!("\x1b[38;2;16;235;160mv{}\x1b[0m", env!("CARGO_PKG_VERSION"))
        }
        _ => format!("v{}", env!("CARGO_PKG_VERSION"))
            .bright_green()
            .to_string(),
    };
    let tagline = format!("{} {}", dash, "Terminal Media Downloader").bold();
    let line1_styled = format!("  {} {} {}", brand, version, tagline);

    let help_kw = match color {
        ColorLevel::TrueColor => "\x1b[38;2;168;85;247m'help'\x1b[0m".to_string(),
        _ => "'help'".magenta().bold().to_string(),
    };
    let line2_styled = match color {
        ColorLevel::TrueColor => format!(
            "  \x1b[38;2;160;175;195mType a URL to start, {} \x1b[38;2;160;175;195mfor commands\x1b[0m",
            help_kw
        ),
        _ => format!("  Type a URL to start, {} for commands", help_kw),
    };

    let top = format!("{}{}{}", left_top, h_grad, right_top);
    let mid1 = format!("{}{}{}{}", v_left, line1_styled, " ".repeat(pad1), v_right);
    let mid2 = format!("{}{}{}{}", v_left, line2_styled, " ".repeat(pad2), v_right);
    let bot = format!("{}{}{}", left_bot, h_grad, right_bot);

    format!("{}\n{}\n{}\n{}", top, mid1, mid2, bot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_banner_quiet() {
        let b = render_banner(&ThemeMode::Unicode, ColorLevel::None, true);
        assert!(b.is_empty());
    }

    #[test]
    fn test_banner_ascii() {
        let b = render_banner(&ThemeMode::Ascii, ColorLevel::None, false);
        assert!(b.contains("DWDR v"));
        assert!(b.contains("Type a URL to start"));
    }
}
