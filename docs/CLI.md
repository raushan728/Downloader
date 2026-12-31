# CLI Reference Guide

DWDR features a flexible command-line interface powered by Clap, providing direct downloads, an interactive terminal shell, and configuration management.

---

## Command Syntax

```bash
dwdr [OPTIONS] [URL]
dwdr [COMMAND]
```

---

## Global Options & Flags

| Flag | Description |
| --- | --- |
| `[URL]` | Directly downloads the provided media URL using Smart Fallback quality matching. |
| `-f`, `--force` | Force overwrite existing destination media files without prompting. |
| `--no-animation` | Disables dynamic terminal animations, spinners, and live progress bars (forces plain linear output). |
| `-q`, `--quiet` | Suppresses the startup banner, non-essential greetings, and informational status chatter. |
| `--show-desc` | Shows the full video description in terminal output (hidden by default). |
| `--native-term` | Uses ASCII borders and 256-color safe output for native or legacy terminals. |
| `--cookies <BROWSER_OR_FILE>` | Browser name (`brave`, `chrome`, `edge`, `firefox`, `opera`, `vivaldi`, `chromium`, `safari`, `auto`) or path to `cookies.txt` for Smart Cookie Fallback authentication. |
| `-h`, `--help` | Prints help information, commands, and examples. |
| `-V`, `--version` | Prints compiled binary version information. |

### Environment Overrides & Proxies

DWDR respects the following environment variables:
- `DWDR_CONFIG_PATH`: Custom path or directory for `config.toml`.
- `DWDR_YTDLP_PATH`: Path override for the `yt-dlp` executable (bypasses internal dependency checks; used for custom engines or hermetic offline testing).
- `DWDR_FFMPEG_PATH`: Path override for the `ffmpeg` executable (bypasses internal dependency checks; used for custom engines or hermetic testing).
- `DWDR_PROXY`: Top-priority proxy URL for all dependency and binary downloads (e.g., `http://127.0.0.1:8080` or `socks5://127.0.0.1:1080`).
- `HTTPS_PROXY` / `https_proxy`: Standard HTTPS proxy.
- `ALL_PROXY` / `all_proxy`: General fallback proxy (supports HTTP, HTTPS, and SOCKS5).
- `HTTP_PROXY` / `http_proxy`: Plain HTTP proxy.

---

## Core Workflows

### 1. Direct Download (Smart Fallback)

Provide a valid URL directly as an argument:

```bash
dwdr "https://www.youtube.com/watch?v=VIDEO_ID"
```

- DWDR extracts available streams without fetching unnecessary playlist items (`--no-playlist`).
- If a format matching your configured `default_quality` (e.g. `1080p`) exists, it begins downloading immediately.
- If the exact requested quality is unavailable, Smart Fallback automatically selects the nearest lower resolution tier (unless `default_quality` is configured as `"always ask"`, which prompts interactive stream selection).
- If a file with the same title already exists in the download directory, DWDR halts to prevent accidental overwrites unless `--force` (or `-f`) is supplied:
  ```bash
  dwdr "https://www.youtube.com/watch?v=VIDEO_ID" --force
  ```
- Download destination defaults to `~/Downloads/DWDR`. Custom directories can be set via `dwdr config` or `dwdr config set path <DIR>`.

### 2. Interactive Terminal Shell (REPL)

Run `dwdr` with no arguments:

```bash
dwdr
```

You are greeted with the interactive prompt:

```text
┌───────────────────────────────────────────────────┐
│  DWDR v0.2.1 — Terminal Media Downloader          │
│  Type a URL to start, 'help' for commands         │
└───────────────────────────────────────────────────┘
dwdr >
```
*(In plain or `--quiet` mode, displays clean single-line guidance instead of the boxed banner).*

- Enter any supported media URL to inspect, resolve format, and enqueue.
- Downloads run concurrently in the background up to `max_parallel_downloads` without blocking the cursor.
- Tasks exceeding the parallel limit wait in a FIFO queue and start automatically when slots free up.
- Type `status` (or `status live` / `status -l`) to launch the live in-place progress monitor of active downloads and queued counts (press Enter, `q`, or `Esc` to detach, or `c` to cancel downloads with confirmation).
- Type `list` to view a complete session report with active download metrics, completed file locations (verifying physical existence on disk), and failure reasons.
- Type `queue` to inspect queue limits and waiting tasks in FIFO order.
- Type `queue live` (or `queue -l`) to launch an in-place real-time visual monitor of queue slots and active task progress.
- Type `active` to take a fast static status snapshot of active and queued downloads without entering live view.
- Type `wait` to pause and wait until all active and queued downloads finish (press `Esc` or `q` to detach back to the prompt).
- Type `cancel` to abort running downloads, flush the waiting queue, and print the cancelled counts.
- Type `desc`, `desc on`, or `desc off` to view the last fetched media description or toggle automatic description display.
- Type `config` or `settings` to launch the interactive settings menu (disabled while downloads are actively in flight).
- Type `cls` or `clear` to clear the terminal screen buffer while keeping the startup banner.
- Type `help` to display interactive shell command syntax.
- Type `exit`, `quit`, or `q` (or press `Ctrl+C`) to exit the session (prompts for confirmation if background downloads are active).

---

## Subcommands

### `dwdr config`

Manage user configuration stored in `~/.dwdr/config.toml`.

#### Interactive Mode
Run without arguments to launch the guided interactive configuration prompt:

```bash
dwdr config
```

Features native OS folder picker (`rfd`) and interactive selection menus. In non-TTY or automated environments, this command exits with an error directing users to `dwdr config set` or direct file editing.

#### Show Current Configuration
Display active persistent configuration settings:

```bash
dwdr config show
```

#### Set Configuration Keys Programmatically
Update specific keys from scripts or terminal commands (supports canonical keys and short aliases):

```bash
dwdr config set quality 720p
dwdr config set path /path/to/downloads
dwdr config set parallel 5
dwdr config set compat true
dwdr config set animations false
dwdr config set theme unicode
dwdr config set bell true
dwdr config set cookies brave
```

Validation bounds enforced:
- `quality` (or `default_quality`): Must be one of `"always ask"`, `"best"`, `"8k"`, `"4k"`, `"2k"`, `"1080p"`, `"720p"`, `"480p"`, `"360p"`, `"240p"`, `"144p"`, `"audio"`.
- `parallel` (or `max_parallel_downloads`): Integer between `1` and `16`.
- `path` (or `download_path`): Must point to an existing directory with write permissions.
- `compat` (or `compat_mode`): Boolean flag (accepts `true`/`false`, `yes`/`no`, `on`/`off`, `1`/`0`) prioritizing AVC/H.264 + AAC codecs for legacy player compatibility.
- `animations` (or `animation`): Boolean flag toggling UI animations, spinners, and live progress bars.
- `auto_watch` (or `autowatch`): Boolean flag automatically opening the live download monitor upon enqueuing.
- `bell`: Boolean flag sounding the terminal bell on download completion.
- `theme`: Theme mode (`"auto"`, `"unicode"`, `"ascii"`).
- `cookies` (or `cookie`): Browser preset (`"brave"`, `"chrome"`, `"edge"`, `"firefox"`, `"opera"`, `"vivaldi"`, `"chromium"`, `"safari"`, `"auto"`), path to `cookies.txt` (or prefix `file:` / `browser:`), or `"none"`/`"off"`/`"clear"`/`"disabled"` to disable. Typo suggestions are automatically displayed if misspelled (e.g., `breve` suggests `brave`).

DWDR uses Smart Cookie Fallback: requests probe anonymously first, and cookies are sent only when challenged by platform bot verifications, login walls, follower-restricted media, or HTTP 429 rate limits (which trigger an automatic 1.5s backoff). Note that accessing private media requires your account to follow the creator and not be blocked.

If a download is actively running in another DWDR process, configuration changes are blocked by `active_downloads.lock`. To override this concurrency lock, append `--force`:

```bash
dwdr config set parallel 16 --force
```
*(Note: `--force` only bypasses active download concurrency locks; validation bounds and existing directory checks remain strictly enforced.)*

#### Reset Configuration
Restore settings to factory defaults:

```bash
dwdr config reset
```

Prompts for confirmation (`[y/N]`) before resetting. Use `--force` to bypass confirmation in automated scripts:

```bash
dwdr config reset --force
```

---

### `dwdr update`

Forces an immediate redownload and verification of internal engine dependencies (`yt-dlp` and `ffmpeg`) stored in `~/.dwdr/deps/`:

```bash
dwdr update
```

- Platform detection automatically resolves appropriate architecture binaries: Linux x86_64, Linux ARM64 (`aarch64`), macOS x86_64, macOS Apple Silicon ARM64, and Windows x86_64.
- Network requests route through proxy environment variables (HTTP, HTTPS, SOCKS5) when configured.
- Implements exponential backoff retry logic (up to 5 attempts with 1s, 2s, 4s, 8s, 16s delay and a 300s timeout) covering both connection and complete body streaming on transient network failures.
- Checks existing binaries before updating; if an engine binary is in use or locked by another process, prints a warning and halts rather than reporting false success.
- Downloads are staged in temporary `.tmp` files and validated with executable magic headers before replacing active binaries.

---

### `dwdr self-update`

Updates the DWDR command-line tool itself to the latest release published on GitHub:

```bash
dwdr self-update
```

- Inspects CPU architecture and operating system, downloading the exact matching binary: `dwdr-linux`, `dwdr-linux-arm64`, `dwdr-mac`, `dwdr-mac-arm64`, or `dwdr-windows.exe`.
- Performs a pre-flight write check on the installation directory; if running from a system location without write permissions (e.g., `/usr/local/bin`), provides clear guidance to re-run with elevated privileges (`sudo dwdr self-update`).
- Verifies downloaded release assets with executable integrity checks (`is_valid_executable`) before replacing the running binary.
- On Unix, replaces the running binary atomically with executable permissions (`0o755`).
- On Windows, renames the active executable to `.old` to bypass file locking, replacing it with the new binary and cleaning up `.old` on startup.

---

## Exit Codes

DWDR returns standard POSIX exit status codes:

| Exit Code | Meaning | Description |
| :--- | :--- | :--- |
| `0` | Success | The requested operation completed successfully (download finished, configuration updated, or shell exited cleanly). |
| `1` | Error | An error occurred (invalid URL syntax, media extraction failure, network disconnection, engine failure, or invalid configuration parameters). |


