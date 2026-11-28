# Troubleshooting Guide

Solutions for common runtime, hotkey, rendering, OCR, and configuration issues in **Luixiang**.

## Second Launch Does Nothing

Luixiang enforces a single instance per Windows user session via the named mutex `Local\Luixiang.SingleInstance`. If `luixiang.exe` is already running, launching another copy exits immediately without opening a second notch.

- Check the Windows system tray (including the hidden icons overflow area), right-click **Luixiang**, and click **Exit** before relaunching.
- If the process is unresponsive, end `luixiang.exe` from Task Manager.

## Global Hotkeys Do Not Respond

`Ctrl + Alt + Space` (`Ask Luixiang`) and `Ctrl + Alt + T` (`Smart OCR`) are registered with Windows `RegisterHotKey`. If another application already owns either shortcut, registration fails silently on startup.

- Close or reconfigure any launcher, clipboard manager, or screenshot utility using `Ctrl + Alt + Space` or `Ctrl + Alt + T`.
- Right-click the tray icon -> **Exit**, then start `luixiang.exe` again.

## Notch Disappears in Fullscreen Apps

By default, `hide_fullscreen=1` hides the collapsed notch whenever Windows reports a fullscreen application (`SHQueryUserNotificationState`).

- Open **Settings...** -> **General** (or **Appearance**) and turn off **Hide in fullscreen**, or set `hide_fullscreen=0` in `%LOCALAPPDATA%\Luixiang\settings.txt`.

## Wrong Monitor or Scale

- Right-click the tray icon and choose **Display** to select **Main display** (`display=-1`) or a specific monitor index.
- Right-click the tray icon -> **Notch size** to switch between `Auto`, `100%`, `115%`, `130%`, and `150%` (`notch_size=0..4`).
- You can also click monitors visually in **Settings...** -> **Display**.

## Media Controls Stay Empty

Luixiang reads playback state through Windows System Media Transport Controls (WinRT SMTC).

- Verify that your media player or browser (such as Spotify, Edge, Chrome, or Windows Media Player) publishes media sessions to Windows.
- Synced lyrics lookup via `LRCLIB` (`lrclib.net`) runs only when `lyrics=1` and internet access is available; if a track has no entry or the request fails, playback controls continue working normally.

## Smart OCR Copies No Text

`Ctrl + Alt + T` launches `ms-screenclip:` and reads the resulting `CF_DIB` bitmap from the clipboard using Windows `OcrEngine`.

- Complete the snip selection after pressing `Ctrl + Alt + T`; cancelling the overlay leaves nothing new to recognize.
- Ensure at least one Windows OCR language pack matching your screen text is installed under **Windows Settings -> Time & language -> Language & region**.

## Ask Luixiang Returns Errors

- Confirm internet access to `generativelanguage.googleapis.com`.
- Open **Settings...** -> **Ask Luixiang**, click **Clear**, copy a valid Gemini API key to the clipboard, and click **Paste key**.
- Never share `%LOCALAPPDATA%\Luixiang\ai.key` when reporting bugs.

## Reset Configuration to Defaults

1. Right-click the tray icon -> **Exit**.
2. Delete or rename `%LOCALAPPDATA%\Luixiang\settings.txt`.
3. Start `luixiang.exe` again to regenerate default settings.

## Legacy `NusaApp` Files Were Not Migrated

Automatic migration of `settings.txt`, `water.txt`, `todo.txt`, `shelf.txt`, and `ai.key` from `%LOCALAPPDATA%\NusaApp` runs once only when `%LOCALAPPDATA%\Luixiang` does not exist yet. If `%LOCALAPPDATA%\Luixiang` was already created, close Luixiang and copy any needed files manually.

## Windows SmartScreen Warning on Unsigned Binaries

Local builds and unsigned release archives may trigger a Windows Defender SmartScreen prompt on first launch. When downloading from GitHub Releases, verify the archive checksum against `SHA256SUMS.txt` before running.
