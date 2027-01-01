use std::fmt::Display;

use colored::Colorize;

/// Display theme mode for character sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Unicode,
    Ascii,
}

/// Detects legacy/native terminals (e.g. Linux tty, dumb/vt100) where
/// Unicode box-drawing or 24-bit TrueColor can misalign or render washed-out colors.
pub fn is_native_legacy_terminal() -> bool {
    let has_modern_host = std::env::var_os("VSCODE_PID").is_some()
        || std::env::var_os("WT_SESSION").is_some()
        || std::env::var("TERM_PROGRAM").ok().is_some_and(|p| {
            matches!(
                p.as_str(),
                "vscode" | "iTerm.app" | "WezTerm" | "Alacritty" | "kitty" | "ghostty"
            )
        });
    if has_modern_host {
        return false;
    }

    if let Ok(term) = std::env::var("TERM")
        && matches!(term.as_str(), "dumb" | "linux" | "vt100" | "vt220")
    {
        return true;
    }

    false
}

impl ThemeMode {
    /// Detects the optimal theme mode based on terminal capabilities.
    pub fn detect(preference: &str) -> Self {
        match preference.to_lowercase().as_str() {
            "ascii" => ThemeMode::Ascii,
            "unicode" => ThemeMode::Unicode,
            _ => {
                if is_native_legacy_terminal() {
                    ThemeMode::Ascii
                } else if supports_unicode::on(supports_unicode::Stream::Stdout) {
                    ThemeMode::Unicode
                } else {
                    ThemeMode::Ascii
                }
            }
        }
    }
}

/// Color capability level for terminal styling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorLevel {
    TrueColor,
    Ansi256,
    Ansi16,
    None,
}

/// Converts an 8-bit RGB triple to the nearest xterm 256-color 6x6x6 cube index (16..=231).
pub fn rgb_to_ansi256(r: u8, g: u8, b: u8) -> u8 {
    let r6 = (r as u16 * 5 + 127) / 255;
    let g6 = (g as u16 * 5 + 127) / 255;
    let b6 = (b as u16 * 5 + 127) / 255;
    (16 + 36 * r6 + 6 * g6 + b6) as u8
}

impl ColorLevel {
    /// Detects color capability level adhering to NO_COLOR and terminal traits.
    pub fn detect() -> Self {
        if std::env::var("NO_COLOR").is_ok_and(|v| !v.is_empty()) {
            return ColorLevel::None;
        }
        // macOS Terminal.app only supports 256 colors, not 24-bit TrueColor.
        if std::env::var("TERM_PROGRAM").ok().as_deref() == Some("Apple_Terminal") {
            return ColorLevel::Ansi256;
        }
        let has_truecolor_host = cfg!(target_os = "windows")
            || std::env::var_os("WT_SESSION").is_some()
            || std::env::var_os("VSCODE_PID").is_some()
            || std::env::var("COLORTERM")
                .ok()
                .is_some_and(|v| v.eq_ignore_ascii_case("truecolor") || v == "24bit")
            || std::env::var("TERM_PROGRAM").ok().is_some_and(|p| {
                matches!(
                    p.as_str(),
                    "vscode" | "iTerm.app" | "WezTerm" | "Alacritty" | "kitty" | "ghostty"
                )
            });
        match supports_color::on(supports_color::Stream::Stdout) {
            Some(support) if support.has_16m || has_truecolor_host => ColorLevel::TrueColor,
            Some(support) if support.has_256 => ColorLevel::Ansi256,
            Some(support) if support.has_basic => ColorLevel::Ansi16,
            _ if has_truecolor_host => ColorLevel::TrueColor,
            _ => ColorLevel::None,
        }
    }
}

pub const SPINNER_UNICODE: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
pub const SPINNER_ASCII: &[&str] = &["|", "/", "-", "\\"];

pub const BLOCK_CHARS_UNICODE: &[char] = &[' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];
pub const BLOCK_CHARS_ASCII: &[char] = &[' ', '#'];

pub const SPARKLINE_UNICODE: &[char] = &['\u{2581}', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
pub const SPARKLINE_ASCII: &[char] = &['_', '.', '-', '=', '^'];

pub const CHECK_UNICODE: &str = "✓";
pub const CHECK_ASCII: &str = "+";

pub const CROSS_UNICODE: &str = "✗";
pub const CROSS_ASCII: &str = "x";

pub const ARROW_UNICODE: &str = "›";
pub const ARROW_ASCII: &str = ">";

pub const BOX_TL_UNICODE: &str = "┌";
pub const BOX_TR_UNICODE: &str = "┐";
pub const BOX_BL_UNICODE: &str = "└";
pub const BOX_BR_UNICODE: &str = "┘";
pub const BOX_H_UNICODE: &str = "─";
pub const BOX_V_UNICODE: &str = "│";

pub const BOX_TL_ASCII: &str = "+";
pub const BOX_TR_ASCII: &str = "+";
pub const BOX_BL_ASCII: &str = "+";
pub const BOX_BR_ASCII: &str = "+";
pub const BOX_H_ASCII: &str = "-";
pub const BOX_V_ASCII: &str = "|";

/// Terminal rendering tick rate: 80ms interval (12.5 FPS) provides smooth progress without saturating stdout.
pub const TICK_MS: u64 = 80;

/// Silence duration (2 seconds) after which an active stream is deemed stalled and speed is decayed toward zero.
pub const STALL_THRESHOLD: std::time::Duration = std::time::Duration::from_secs(2);

/// Speed sample ingestion interval (250ms = 4 Hz).
/// Decoupled from the 80ms render tick so the 20-sample sparkline window spans ~5 seconds of download history.
pub const SAMPLE_INTERVAL_MS: u64 = 250;

/// Maximum horizontal column width allocated to the progress bar glyphs.
pub const BAR_WIDTH_MAX: usize = 30;

/// Breakpoint (>= 85 columns): Enables phase stepper, sub-character bar, and speed sparkline buffer.
pub const BREAKPOINT_WIDE: usize = 85;

/// Breakpoint (>= 75 columns): Column width threshold for full format table layout without aggressive truncation.
pub const BREAKPOINT_TABLE: usize = 75;

/// Breakpoint (>= 65 columns): Drops the sparkline buffer and shortens bar width.
pub const BREAKPOINT_COMPACT: usize = 65;

/// Breakpoint (>= 45 columns): Drops the visual progress bar, displaying numeric stats only.
/// Terminals below 45 columns switch to micro mode (percent and speed only).
pub const BREAKPOINT_NARROW: usize = 45;

/// Capacity of the recent speed history ring buffer for sparkline rendering.
pub const SPARKLINE_SAMPLES: usize = 20;

/// Returns symbol for checkmark.
pub fn symbol_check(theme: &ThemeMode) -> &'static str {
    match theme {
        ThemeMode::Unicode => CHECK_UNICODE,
        ThemeMode::Ascii => CHECK_ASCII,
    }
}

/// Returns symbol for cross/error.
pub fn symbol_cross(theme: &ThemeMode) -> &'static str {
    match theme {
        ThemeMode::Unicode => CROSS_UNICODE,
        ThemeMode::Ascii => CROSS_ASCII,
    }
}

/// Returns symbol for arrow.
pub fn symbol_arrow(theme: &ThemeMode) -> &'static str {
    match theme {
        ThemeMode::Unicode => ARROW_UNICODE,
        ThemeMode::Ascii => ARROW_ASCII,
    }
}

/// Box borders matching selected theme.
pub struct BoxChars {
    pub tl: &'static str,
    pub tr: &'static str,
    pub bl: &'static str,
    pub br: &'static str,
    pub h: &'static str,
    pub v: &'static str,
}

pub fn box_chars(theme: &ThemeMode) -> BoxChars {
    match theme {
        ThemeMode::Unicode => BoxChars {
            tl: BOX_TL_UNICODE,
            tr: BOX_TR_UNICODE,
            bl: BOX_BL_UNICODE,
            br: BOX_BR_UNICODE,
            h: BOX_H_UNICODE,
            v: BOX_V_UNICODE,
        },
        ThemeMode::Ascii => BoxChars {
            tl: BOX_TL_ASCII,
            tr: BOX_TR_ASCII,
            bl: BOX_BL_ASCII,
            br: BOX_BR_ASCII,
            h: BOX_H_ASCII,
            v: BOX_V_ASCII,
        },
    }
}

/// Formats text with a cyan-to-green gradient according to completion ratio (0.0 to 1.0).
pub fn style_cyan_to_green<T: Display>(text: T, ratio: f64, color: ColorLevel) -> String {
    let r_clamped = ratio.clamp(0.0, 1.0);
    match color {
        ColorLevel::TrueColor => {
            // Interpolate from Cyan (0, 255, 255) to Green (0, 255, 0)
            let blue = ((1.0 - r_clamped) * 255.0) as u8;
            format!("\x1b[38;2;0;255;{}m{}\x1b[0m", blue, text)
        }
        ColorLevel::Ansi256 => {
            let blue = ((1.0 - r_clamped) * 255.0) as u8;
            let code = rgb_to_ansi256(0, 255, blue);
            format!("\x1b[38;5;{}m{}\x1b[0m", code, text)
        }
        ColorLevel::Ansi16 => {
            let s = text.to_string();
            if r_clamped >= 0.85 {
                s.green().to_string()
            } else {
                s.cyan().to_string()
            }
        }
        ColorLevel::None => text.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_mode_detection() {
        assert_eq!(ThemeMode::detect("ascii"), ThemeMode::Ascii);
        assert_eq!(ThemeMode::detect("unicode"), ThemeMode::Unicode);
    }

    #[test]
    fn test_symbols() {
        assert_eq!(symbol_check(&ThemeMode::Unicode), "✓");
        assert_eq!(symbol_check(&ThemeMode::Ascii), "+");
        assert_eq!(symbol_cross(&ThemeMode::Unicode), "✗");
        assert_eq!(symbol_cross(&ThemeMode::Ascii), "x");
    }

    #[test]
    fn test_gradient_none() {
        let s = style_cyan_to_green("hello", 0.5, ColorLevel::None);
        assert_eq!(s, "hello");
    }

    #[test]
    fn test_rgb_to_ansi256_bounds() {
        assert_eq!(rgb_to_ansi256(0, 0, 0), 16);
        assert_eq!(rgb_to_ansi256(255, 255, 255), 231);
        let cyan = rgb_to_ansi256(0, 229, 255);
        assert!((16..=231).contains(&cyan));
    }

    #[test]
    fn test_gradient_truecolor() {
        let s = style_cyan_to_green("test", 1.0, ColorLevel::TrueColor);
        assert!(s.contains("\x1b[38;2;0;255;0m"));
    }
}
