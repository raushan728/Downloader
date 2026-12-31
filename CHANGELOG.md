# Changelog

All notable changes to the DWDR project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.2.1] - 2026-12-31

### Added

- **Terminal Markdown & Neon UI (`ui::markdown`, `ui::banner`, `ui::spinner`)**: Added lightweight markdown rendering (`render_markdown`), 4-color neon horizontal rules (`render_neon_rule`), left-to-right running color shimmer on spinners and `wait` (`render_shimmer_text`, `render_sweep_bar`), and multi-color neon banner styling.
- **Video Description Toggle (`cli::router`, `cli::shell`, `engine::downloader`)**: Extracted `uploader` and `description` in `VideoInfo`, hiding full descriptions by default with `--show-desc` (CLI/REPL) and `desc` / `desc on` / `desc off` commands in the interactive shell.
- **Format Picker & Wait Detach Controls (`cli::prompts`, `cli::shell`)**: Added a `Cancel` option and `Esc to cancel` hint to format selection, added `Esc`/`q` detach support to `wait`, and added `q` as an exit alias alongside `exit` and `quit`.
- **Engine Download Progress (`engine::updater`)**: Added an `indicatif` progress bar when downloading missing `yt-dlp` and `FFmpeg` binaries.

### Changed

- **Cleaner Terminal Output & 1s Update Cadence (`engine::downloader`, `engine::queue`, `ui::progress`, `ui::format_table`, `cli::prompts`, `cli::shell`)**: Throttled download progress, ETA, and terminal title updates to 1 second; cleared wrapped finalizing frames on completion; removed `[R]` and `Ratio` from the format table and trailing sparkline from the live progress bar; replaced `===` headings and `[#N]` badges with neon `▌` headers and `• [N]` badges in Unicode mode; preserved the banner on `clear`; updated `active` to show status without a progress bar; reported exact active/queued counts on `cancel`; initialized `interactive_config` sub-menus on the current setting; and set `PYTHONIOENCODING=utf-8` / `PYTHONUTF8=1` on `yt-dlp` invocations.
- **README (`README.md`)**: Removed the demo GIF/MP4 video block.

## [0.2.0] - 2026-10-26

### Added

- **Phase Stepper Merge Tracking & Contrast Parity (`ui::progress`, `engine::downloader`, `engine::queue`)**: Enabled stepper progression through the media finalizing stage (`[✓ Video] › [✓ Audio] › >Merge<`), and upgraded inactive stepper elements to high-legibility `bright_black` across modern terminal emulators.
- **Progressive Stream Priority & Facebook HD/SD Support (`engine::downloader`)**: Added `"hd"` (720p) and `"sd"` (480p) resolution mapping and prioritized direct progressive streams over adaptive DASH manifests, preventing Facebook 403 Forbidden errors and fixing filesize estimates.
- **Queue Error Reporting & Failed Task Visibility (`engine::queue`, `cli::shell`)**: Guaranteed failure error reporting upon live monitor exit, added failed and completed task summaries to `render_status_snapshot`, and flushed pending notifications prior to prompt rendering.
- **Cookie Database Lock Detection & Guidance (`engine::downloader`, `cli::shell`, `ui::card`)**: Added `is_cookie_lock_error` to detect Chromium SQLite database locks on Windows (`issues/7271`). Enhanced troubleshooting hints to provide clear options (close browser or use exported `cookies.txt`), clarified multi-platform browser login requirements, and suppressed misleading engine update warnings during local file-lock errors.
- **Windows UTF-8 Console Support (`cli::shell`)**: Automatic activation of code page 65001 (`SetConsoleOutputCP` / `SetConsoleCP`) on Windows startup with clean state restoration on exit, enabling full Unicode and Devanagari/Hindi font rendering in standard Windows command prompts.
- **Console QuickEdit & UTF-8 Support (`cli::shell`)**: Ensures `ENABLE_QUICK_EDIT_MODE` and extended flags remain enabled on Windows stdin so right-click and clipboard pasting operate smoothly in interactive prompts, paired with automatic UTF-8 code page 65001 activation and clean restoration on exit.
- **Queue Progress Stepper Parity (`engine::queue`)**: Integrated `render_foreground_frame` with phase stepper (`Video › Audio › Merge`) across concurrent queue and status monitoring views.

### Changed

- **Live Queue Flicker Elimination & Atomic Output (`engine::queue`)**: Wrapped in-place live dashboard repaints inside atomic synchronized update blocks (`\x1b[?2026h ... \x1b[?2026l`) and rewrote row rendering to overwrite line-by-line via `\x1b[2K`, eliminating terminal screen blanking and redraw blinking.
- **Windows Terminal Resize & Auto-Wrap Protection (`engine::queue`)**: Clamped all live queue monitor lines strictly within `width - 2` columns and added terminal width change detection (`last_term_w`), preventing Windows Terminal soft-wrap buffer corruption (`DECAWM`) and line cascading during window resizing.
- **Queue Progress Refresh Rate Throttling (`engine::queue`)**: Synchronized live queue rendering to a steady 500ms throttle interval (matching foreground download behavior) while retaining 80ms keyboard responsiveness and smooth finalizing animations.
- **Format Table Column Alignment (`ui::format_table`)**: Standardized Size (18 cols) and Codec (7 cols) column widths with strict padding across headers and rows, ensuring vertical pipes `|` align across all rows and estimated filesize formats.
- **Terminal Resize Wrap Ghost Line Elimination (`engine::downloader`)**: Tracks terminal dimension changes during active downloads and clears multi-line wrapped rows via `crossterm::cursor::MoveUp` and `Clear(FromCursorDown)`, preventing repeated stepper line duplication on Windows Conhost and Unix terminals.
- **Progress Refresh Rate Throttling (`engine::downloader`)**: Throttled download progress rendering interval to 500ms to eliminate rapid visual jitter and ease console buffer load, while retaining 80ms refresh for finalizer phase animations.
- **Terminal Resize & Auto-Wrap Protection (`ui::progress`, `engine::downloader`)**: Clamped single-line download progress bar rendering to `terminal_width - 2` columns and upgraded line clearing to `\x1b[2K`, eliminating soft-wrap line buffer concatenation and visual corruption during terminal resizing and maximizing on Windows conhost and Unix terminals.
- **Engine Download Resilience & Retry Backoff (`engine::updater`, `cli::shell`)**: Added a 300-second request timeout to the HTTP client and expanded exponential backoff retry attempts to 5 iterations for `yt-dlp` and `ffmpeg` engine downloads, paired with actionable troubleshooting tips on setup failures.

## [0.1.0] - 2026-10-24

### Added

- **Direct & Interactive Media Downloading**: Single-command downloads (`dwdr <URL>`) with Smart Quality Fallback, and an interactive REPL shell (`dwdr`) with real-time progress streaming.
- **Concurrent Task Queue**: Multi-download worker pool bounded by `max_parallel_downloads` with FIFO queue scheduling, slot tracking, and live monitoring (`status`, `queue live`).
- **Zero External Dependencies**: Isolated runtime engines (`yt-dlp` and `ffmpeg`) stored in `~/.dwdr/deps/` with multi-architecture detection (x86_64 and ARM64 on Linux, macOS, and Windows).
- **Modular Terminal UI Subsystem (`src/ui`)**: Pure renderers with Unicode and ASCII themes (`ThemeMode`), automatic color depth detection (`ColorLevel`), and plain-mode linear output fallback.
- **Display Sanitization & Escape-Sequence Protection (`ui::text`)**: Security sanitization stripping ANSI escape sequences, OSC/CSI controls, and C1 bytes from untrusted media titles and engine errors.
- **Time-Based Speed Smoothing & Sparkline Visuals (`ui::smooth`, `ui::progress`)**: EMA speed smoother with fixed-interval sampling, 0-to-max sparkline scaling with baseline glyphs, and eased progress interpolation.
- **Dynamic Formatting & Responsive Cards (`ui::card`, `ui::format_table`)**: Responsive completion cards and auto-wrapping error cards with context-aware troubleshooting hints (HTTP 429, bot checks, disk space, geo-blocks), plus responsive column truncation for format selection tables.
- **Live Queue Dashboard & Header Metrics (`engine::queue`)**: In-place status monitoring with synchronized terminal output sequences (`\x1b[?2026h`), frame deduplication, aggregate download speeds, and non-blocking cancellation confirmation dialog.
- **Structured Numeric Progress Parsing (`engine::downloader`)**: Numeric progress template support with combined video/audio progress computation and distinct phase step transitions.
- **Terminal Title & Taskbar Progress Safeguards**: OSC 0 title and taskbar progress writes deduplicated, sanitized against control injection, and restored on exit or interruption.
- **Terminal State Restoration & Clean Redraws**: Robust terminal cleanup on error, signal, and exit, preventing line wrapping and broken raw mode.
- **New CLI Flags & Configuration Keys**: `--no-animation`, `-q`/`--quiet`, and `--cookies <BROWSER_OR_FILE>` CLI flags; `animations`, `auto_watch`, `bell`, `theme`, and `cookies` configuration keys with lenient boolean parsing, typo suggestions, and browser preset resolution (`brave`, `chrome`, `edge`, `firefox`, `opera`, `vivaldi`, `chromium`, `safari`, `auto`, or custom `cookies.txt`).
- **Platform Authentication & Smart Cookie Fallback (`engine::downloader`)**: Multi-platform session cookie routing with anonymous-first fallback probing, HTTP 429 rate limit backoff, follower-only access guidance, and automatic error classification across YouTube, Instagram, Facebook, TikTok, and Twitter/X.
- **Persistent Selection Cursor in Configuration Menu (`cli::prompts`)**: Preserves cursor index across menu edits so returning to the configuration menu highlights the most recently edited setting.
- **Network Resilience & Proxy Routing**: Proxy support (`DWDR_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, `HTTP_PROXY`) and exponential backoff retry on transient network errors.
- **Process Group Isolation & Clean Signal Handling**: Unix process group isolation (`process_group(0)`) and Windows process tree termination (`taskkill /F /T`) to cleanly terminate subprocesses and purge partial files on cancellation.
- **Dynamic Filesize Estimation & Responsive Terminal UI**: Multi-tier filesize estimation for platforms lacking explicit metadata, and terminal progress bars that scale dynamically with window width.
- **Duplicate Collision Protection & Overwrite Controls**: Media collision prevention via exact and normalized stem detection, interactive duplicate resolution dialogs (overwrite or save as unique copy), and `--force` (`-f`) flag for automated overwrites and configuration concurrency lock overrides.
- **Self-Healing Configuration**: TOML configuration with validation bounds, custom path directory resolution, cross-process download locks, and non-TTY safety guards.
- **Hermetic Testing Suite**: Offline test suite with centralized mock binary harnesses covering CLI subcommands, queue concurrency, and engine error recovery.
