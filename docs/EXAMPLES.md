# Practical Usage & Examples Guide

This guide provides practical walkthroughs of common tasks and workflows in DWDR.

---

## Scenario 1: One-Shot Direct Video Download

If you want to quickly download a video using your default quality setting (default: `1080p`), pass the URL directly to `dwdr`:

```bash
dwdr "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
```

### Terminal Output
```text
Valid URL detected. Resolving engine paths...
INFO: Fetching media details from the server...
Successfully fetched data for: Rick Astley - Never Gonna Give You Up (Official Music Video)
Extracted 9 formats.
INFO: Exact quality (1080p) found: 1080p (mp4, 42.1 MB). Auto-starting download...
[download] [=============>           ]  52.1% [  21.93MiB /   42.10MiB] at    4.25MiB/s ETA 00:04
[download] [=========================] 100.0% Complete!
INFO: Extracting and finalizing media...
SUCCESS: Finalizing complete!
SUCCESS: Download completed successfully! File saved: "Rick Astley - Never Gonna Give You Up (Official Music Video)" in /home/user/Downloads/DWDR
```

---

## Scenario 2: Interactive REPL Shell Session

Run `dwdr` without arguments to launch the interactive shell. This mode is ideal for downloading multiple videos or selecting specific streams manually:

```bash
dwdr
```

### Step-by-Step Shell Walkthrough

```text
INFO: Welcome to DWDR Interactive Shell. Type a URL to download, 'status' for live progress, 'help' for commands, or 'exit' to quit.
dwdr > https://www.youtube.com/watch?v=dQw4w9WgXcQ
INFO: Fetching media details from the server...
INFO: Successfully fetched data for: Rick Astley - Never Gonna Give You Up (Official Music Video)

Rick Astley - Never Gonna Give You Up (Official Music Video) · 03:33 | 9 formats
Description hidden (pass --show-desc or type 'desc' in shell to view)

▌ Select a format to download (Use arrow keys, Enter to select, Esc to cancel):
 > [VIDEO] | 1080p  | mp4  | 42.1 MB
   [VIDEO] | 480p   | mp4  | 18.5 MB
   [VIDEO] | 360p   | mp4  | 11.2 MB
   [AUDIO] | Audio  | m4a  | 3.4 MB
   Cancel
  Format: 1080p (mp4, 42.1 MB)

INFO: Download started for: "Rick Astley - Never Gonna Give You Up (Official Music Video)" [Active: 1/3, Queued: 0]

dwdr > queue

=== Active Downloads (1/3) ===
  [#1] "Rick Astley - Never Gonna Give You Up (Official Music Video)" [1080p (mp4, 42.1 MB)]
       [=============>           ]  52.1% [  21.93MiB /   42.10MiB] at    4.25MiB/s ETA 00:04

=== Queued Downloads (0) ===
  (None)
```

The prompt returns immediately after submitting a download. You can paste more URLs at any time; downloads exceeding your configured parallel capacity (e.g. `3`) automatically wait in the queue and start as slots free up.

---

## Scenario 3: Audio Extraction

To download only the audio track from a video:
1. Start the shell:
   ```bash
   dwdr
   ```
2. Paste the URL.
3. When the format picker appears, navigate to the `[AUDIO]` format:
   ```text
    > [AUDIO] | Audio  | m4a  | 3.4 MB
   ```
4. Press **Enter**. DWDR will download the dedicated audio stream without downloading unnecessary video data.

---

## Scenario 4: Changing Download Path with Native File Picker

You can select a new download directory using your operating system's native graphical folder chooser (`rfd`):

### Option A: From the Terminal
```bash
dwdr config
```

### Option B: From Inside the Interactive Shell
```text
dwdr > config
```

### Menu Interaction
```text
? Configuration Menu (Use arrow keys):
> 1. Download Path (Current: /home/user/Downloads/DWDR)
  2. Default Quality (Current: 1080p)
  3. Max Parallel Downloads (Current: 3)
  4. Compatibility Mode (Current: Disabled (Max Quality))
  5. Save & Exit
  6. Cancel
```

1. Select `1. Download Path` and press **Enter**.
2. Your desktop's native folder dialog will appear (or console prompt in headless mode). Browse to your preferred directory (e.g. `/home/user/Videos`) and confirm.
3. Select `5. Save & Exit` to persist the setting.

---

## Scenario 5: Programmatic Configuration via CLI

To update settings directly from terminal scripts without interactive prompts:

```bash
# Set preferred quality to 720p
dwdr config set quality 720p

# Set max parallel downloads to 5
dwdr config set parallel 5

# Set custom download path
dwdr config set path /media/external/downloads

# Verify changes
dwdr config show
```

### Output
```text
Current Configuration:
download_path: /media/external/downloads
default_quality: 720p
max_parallel_downloads: 5
compat_mode: false
animations: true
auto_watch: true
bell: false
theme: auto
cookies: none
```

---

## Scenario 6: Refreshing Engine Dependencies

If a platform updates its video streaming algorithms and downloads begin failing, refresh your isolated `yt-dlp` and `ffmpeg` engines:

```bash
dwdr update
```

### Output
```text
INFO: Forcing update for core engines...
INFO: Core engine missing. Downloading latest yt-dlp... This will only happen once.
SUCCESS: Engine downloaded successfully!
SUCCESS: All core engines are updated to the latest versions!
```

---

## Scenario 7: Resetting Configuration to Factory Defaults

To discard all custom settings and restore default paths and quality:

```bash
dwdr config reset
```

### Output
```text
SUCCESS: Configuration reset to defaults.
```

---

## Scenario 8: Social Media Downloads & Dynamic Filesize Estimates

When downloading from platforms that omit explicit byte sizes (such as Instagram Reels, Facebook Videos, or X/Twitter clips), DWDR automatically calculates multi-tier bitrate and duration estimates:

```bash
dwdr "https://www.instagram.com/reel/EXAMPLE/"
```

### Format Selection Prompt
```text
INFO: Fetching media details from the server...
INFO: Successfully fetched data for: Sample Reel

▌ Sample Reel · 00:30 | 3 formats

▌ Select a format to download (Use arrow keys, Enter to select, Esc to cancel):
 > [VIDEO] | 1080p  | mp4  | ~18.5 MB (Est.)
   [VIDEO] | 720p   | mp4  | ~9.2 MB (Est.)
   [AUDIO] | Audio  | m4a  | ~1.2 MB (Est.)
   Cancel
```

Formats with server-verified filesizes (e.g. YouTube) display clean exact sizes (e.g. `42.1 MB`), while platforms without explicit size metadata clearly show estimated totals (`~X.X MB (Est.)`) or `Stream Size Pending` for live broadcasts.

---

## Scenario 9: Platform Authentication & Smart Cookie Fallback (YouTube, Instagram, Facebook, X)

DWDR uses Smart Cookie Fallback: requests are always attempted anonymously first. If a platform challenges the request with bot verification ("confirm you're not a bot", captcha), a login wall, private or follower-restricted media, or HTTP 429 rate limits, DWDR automatically retries using your configured browser session cookies. On rate limits, it applies an automatic 1.5-second backoff delay before retrying.

Note: For private or follower-restricted media (such as private Instagram posts, protected tweets on X, or YouTube members-only content), your account must follow the creator and not be blocked.

### Option A: Configure Persistent Browser Cookies
```bash
# Extract cookies from Brave (or chrome, edge, firefox, opera, vivaldi, chromium, safari, auto)
dwdr config set cookies brave

# Or point to an exported cookies.txt file
dwdr config set cookies /path/to/cookies.txt

# Misspelled browser names automatically suggest corrections
dwdr config set cookies breve
# ERROR: Unknown browser or cookie source 'breve'.
# Tip: Did you mean 'brave'?
#      Supported browsers: brave, chrome, edge, firefox, opera, vivaldi, chromium, safari, auto
```

### Option B: One-Shot Download with CLI Flag
```bash
dwdr --cookies brave "https://www.youtube.com/watch?v=VIDEO_ID"
```

### Option C: From the Interactive Shell Menu
```text
dwdr > config
? Configuration Menu (Use arrow keys):
  9. Cookies / Browser Auth (Current: None (Disabled))
? Select Browser for Cookies & Anti-Bot Authentication:
 > Brave
   Chrome
   Edge
   Firefox
   Opera
   Vivaldi
   Chromium
   Safari
   Auto-detect installed browser
   Custom cookies file or profile path...
```
