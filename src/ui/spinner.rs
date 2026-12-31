use std::io::{IsTerminal, Write, stdout};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use colored::Colorize;
use indicatif::ProgressBar;

use crate::ui::UiContext;
use crate::ui::markdown::{render_shimmer_text, style_neon_accent};
use crate::ui::text::truncate_display;
use crate::ui::theme::{
    ColorLevel, SPINNER_ASCII, SPINNER_UNICODE, TICK_MS, ThemeMode, symbol_check, symbol_cross,
};

/// Braille / ASCII spinner wrapper for asynchronous background tasks with left-to-right neon shimmer.
pub struct Spinner {
    pub start_time: Instant,
    pub message: String,
    pub pb: Option<ProgressBar>,
    pub theme: ThemeMode,
    pub color: ColorLevel,
    stop_flag: Arc<AtomicBool>,
    handle: Mutex<Option<JoinHandle<()>>>,
}

impl Spinner {
    pub fn new(message: &str, theme: ThemeMode, color: ColorLevel, animations: bool) -> Self {
        let is_tty = std::io::stdout().is_terminal();
        let stop_flag = Arc::new(AtomicBool::new(false));
        let handle = if animations && is_tty && color != ColorLevel::None {
            let msg_owned = message.to_string();
            let flag = Arc::clone(&stop_flag);
            let ticks = match theme {
                ThemeMode::Unicode => SPINNER_UNICODE,
                ThemeMode::Ascii => SPINNER_ASCII,
            };
            Some(std::thread::spawn(move || {
                let mut tick: u64 = 0;
                while !flag.load(Ordering::Relaxed) {
                    let glyph = ticks[(tick as usize) % ticks.len()];
                    let glyph_styled = style_neon_accent(glyph, color);
                    let max_w = UiContext::current_width().saturating_sub(4);
                    let truncated = truncate_display(&msg_owned, max_w);
                    let shimmer = render_shimmer_text(&truncated, tick, color);
                    print!("\r\x1b[2K{} {}", glyph_styled, shimmer);
                    let _ = stdout().flush();
                    tick = tick.wrapping_add(1);
                    std::thread::sleep(Duration::from_millis(TICK_MS));
                }
            }))
        } else {
            match color {
                ColorLevel::None => println!("INFO: {}", message),
                _ => println!("{}", format!("INFO: {}", message).cyan()),
            }
            None
        };

        Self {
            start_time: Instant::now(),
            message: message.to_string(),
            pb: None,
            theme,
            color,
            stop_flag,
            handle: Mutex::new(handle),
        }
    }

    /// Stops the spinner animation thread and clears the current terminal line.
    pub fn stop_and_clear(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        let handle = self.handle.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some(h) = handle {
            let _ = h.join();
            print!("\r\x1b[2K");
            let _ = stdout().flush();
        }
        if let Some(pb) = &self.pb {
            pb.finish_and_clear();
        }
    }

    /// Completes the spinner and prints a single-line success notification with duration.
    pub fn finish_success(&self, result_msg: &str) {
        let elapsed = self.start_time.elapsed().as_secs_f64();
        self.stop_and_clear();
        let check = symbol_check(&self.theme);
        match self.color {
            ColorLevel::None => {
                println!("SUCCESS: {} ({} {:.1}s)", result_msg, check, elapsed);
            }
            _ => {
                println!(
                    "{}",
                    format!("SUCCESS: {} ({} {:.1}s)", result_msg, check, elapsed).green()
                );
            }
        }
    }

    /// Completes the spinner and prints an informational notification with duration.
    pub fn finish_info(&self, result_msg: &str) {
        let elapsed = self.start_time.elapsed().as_secs_f64();
        self.stop_and_clear();
        let check = symbol_check(&self.theme);
        match self.color {
            ColorLevel::None => {
                println!("INFO: {} ({} {:.1}s)", result_msg, check, elapsed);
            }
            _ => {
                println!(
                    "{}",
                    format!("INFO: {} ({} {:.1}s)", result_msg, check, elapsed).cyan()
                );
            }
        }
    }

    /// Completes the spinner and prints an error notification.
    pub fn finish_error(&self, err_msg: &str) {
        self.stop_and_clear();
        let cross = symbol_cross(&self.theme);
        match self.color {
            ColorLevel::None => {
                eprintln!("ERROR: {} ({})", err_msg, cross);
            }
            _ => {
                eprintln!("{}", format!("ERROR: {} ({})", err_msg, cross).red().bold());
            }
        }
    }
}

impl Drop for Spinner {
    fn drop(&mut self) {
        self.stop_and_clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spinner_plain() {
        let s = Spinner::new(
            "Loading test data",
            ThemeMode::Ascii,
            ColorLevel::None,
            false,
        );
        assert!(s.pb.is_none());
        s.finish_success("Done");
    }

    #[test]
    fn test_spinner_error_and_drop() {
        let s = Spinner::new(
            "Loading fail data",
            ThemeMode::Ascii,
            ColorLevel::None,
            false,
        );
        s.finish_error("Failed");

        // Test drop without explicit finish
        let _s2 = Spinner::new("Early drop test", ThemeMode::Ascii, ColorLevel::None, false);
    }
}
