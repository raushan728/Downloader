use std::io::{IsTerminal, stdout};

use clap::{ColorChoice, CommandFactory, Parser, error::ErrorKind};
use colored::Colorize;
use dwdr::cli::router::{Cli, Commands};
use dwdr::cli::shell::{process_url_ext, reset_terminal_state, start_repl};
use dwdr::config::manager::{ConfigManager, normalize_cookie_value};
use dwdr::engine::downloader::cancel_direct_download;
use dwdr::engine::queue::cancel_global_downloads;
use dwdr::engine::updater::{update_core_engines, update_self};
use dwdr::ui::UiContext;
use dwdr::ui::markdown::render_markdown;
use dwdr::ui::theme::{ColorLevel, ThemeMode};

fn main() {
    #[cfg(target_os = "windows")]
    {
        // Enable VT100 emulation on Windows CMD/PowerShell so ANSI colors do not render as raw escape codes.
        if colored::control::set_virtual_terminal(true).is_err() {
            colored::control::set_override(false);
        }
        dwdr::cli::shell::init_windows_console();
        // Windows locks running executables; self-updates rename the running binary to .old, purged here on next boot.
        if let Ok(current_exe) = std::env::current_exe() {
            let old_exe = current_exe.with_extension("old");
            if old_exe.exists()
                && let Err(e) = std::fs::remove_file(&old_exe)
            {
                eprintln!(
                    "WARNING: Failed to remove obsolete backup executable '{}': {}",
                    old_exe.display(),
                    e
                );
            }
        }
    }

    // Terminate child processes and purge partial files on interrupt.
    static SIGNAL_RECEIVED: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);
    let _ = ctrlc::set_handler(move || {
        if SIGNAL_RECEIVED.swap(true, std::sync::atomic::Ordering::SeqCst) {
            std::process::exit(130);
        }
        cancel_direct_download();
        cancel_global_downloads();
        #[cfg(target_os = "windows")]
        dwdr::cli::shell::restore_windows_console();
        reset_terminal_state();
        eprintln!(
            "{}",
            "\nINFO: Interrupted by user. Cleaned up partial and downloaded files.".yellow()
        );
        std::process::exit(130);
    });

    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) if e.kind() == ErrorKind::DisplayHelp && stdout().is_terminal() => {
            let is_no_color = std::env::var("NO_COLOR").is_ok_and(|v| !v.is_empty());
            let mut cmd = Cli::command().color(if is_no_color {
                ColorChoice::Never
            } else {
                ColorChoice::Always
            });
            let mut help = cmd.render_long_help().to_string();
            let native_flag = std::env::args().any(|a| a == "--native-term");
            let theme = if native_flag {
                ThemeMode::Ascii
            } else {
                ThemeMode::detect("auto")
            };
            let color = if is_no_color {
                ColorLevel::None
            } else {
                ColorLevel::detect()
            };
            if theme == ThemeMode::Unicode && color != ColorLevel::None {
                let md_footer = "\
## Examples
- `dwdr \"https://youtube.com/...\"` — Quick download with Smart Fallback
- `dwdr` — Open Interactive Terminal Shell
- `dwdr config` — Open Interactive Settings Menu
- `dwdr config set quality 720p` — Change default download quality
- `dwdr update` — Force update dependencies
- `dwdr self-update` — Update the DWDR CLI tool itself

## Interactive Shell Commands
- `<URL>` — Start downloading media stream (managed via queue)
- `status` — Real-time live progress monitor of active downloads
- `list` — Summary status report of all downloads in session
- `queue` — Inspect queued tasks and concurrency limits (`queue live` for real-time)
- `wait` — Wait for all active and queued downloads to finish (`Esc`/`q` to detach)
- `cancel` — Cancel active downloads and clear queue
- `desc` — Show or toggle full video description for the last media
- `config` / `settings` — Configure download directory, default quality, and limits
- `cls` / `clear` — Clear terminal screen while preserving banner
- `help` — Display available interactive shell commands
- `exit` / `quit` / `q` — Cancel pending tasks and exit shell";
                if let Some(idx) = help.find("EXAMPLES:") {
                    help.truncate(idx);
                }
                let rendered_md = render_markdown(
                    md_footer,
                    &theme,
                    color,
                    UiContext::current_width().saturating_sub(2).max(24),
                );
                println!("{}\n{}", help.trim_end(), rendered_md);
            } else {
                print!("{}", help);
            }
            return;
        }
        Err(e) => e.exit(),
    };
    let mut config = ConfigManager::load();
    if let Some(ref cookies_override) = cli.cookies {
        match normalize_cookie_value(cookies_override) {
            Ok(normalized) => config.cookies = normalized,
            Err(suggestion) => {
                eprintln!(
                    "{}",
                    format!(
                        "\nERROR: Unknown browser or cookie source '{}'.",
                        cookies_override.trim()
                    )
                    .red()
                );
                if let Some(closest) = suggestion {
                    eprintln!("{}", format!("Tip: Did you mean '{}'?", closest).yellow());
                }
                eprintln!(
                    "{}",
                    "     Supported browsers: brave, chrome, edge, firefox, opera, vivaldi, chromium, safari, auto\n     Or provide a file path: /path/to/cookies.txt\n     To disable cookies: none\n"
                        .yellow()
                );
                std::process::exit(1);
            }
        }
    }
    UiContext::init_with_options(&config, cli.no_animation, cli.quiet, cli.native_term);

    if let Some(url) = cli.url {
        let result = process_url_ext(&url, &mut config, cli.force, cli.show_desc);
        #[cfg(target_os = "windows")]
        dwdr::cli::shell::restore_windows_console();
        reset_terminal_state();
        if result.is_err() {
            std::process::exit(1);
        }
        return;
    }

    if let Some(command) = cli.command {
        match command {
            Commands::Config {
                action,
                key,
                value,
                force,
            } => {
                ConfigManager::handle_cli(&mut config, action, key, value, force);
            }
            Commands::Update => {
                println!("{}", "INFO: Updating core engines...".cyan());
                if let Err(e) = update_core_engines() {
                    eprintln!("{}", format!("\nERROR: {}\n", e).red().bold());
                    #[cfg(target_os = "windows")]
                    dwdr::cli::shell::restore_windows_console();
                    reset_terminal_state();
                    std::process::exit(1);
                } else {
                    println!(
                        "{}",
                        "SUCCESS: All core engines are updated to the latest versions!".green()
                    );
                }
            }
            Commands::SelfUpdate => {
                println!(
                    "{}",
                    "INFO: Updating DWDR CLI to the latest version...".cyan()
                );
                if let Err(e) = update_self() {
                    eprintln!("{}", format!("\nERROR: {}\n", e).red().bold());
                    #[cfg(target_os = "windows")]
                    dwdr::cli::shell::restore_windows_console();
                    reset_terminal_state();
                    std::process::exit(1);
                }
            }
        }
        #[cfg(target_os = "windows")]
        dwdr::cli::shell::restore_windows_console();
        reset_terminal_state();
        return;
    }

    start_repl(&mut config);
    #[cfg(target_os = "windows")]
    dwdr::cli::shell::restore_windows_console();
    reset_terminal_state();
}
