# Configuration Reference

Reference for **Luixiang** CLI flags, global hotkeys, local data files, and persisted `settings.txt` keys.

## CLI Arguments

| Flag | Default | Behavior |
| --- | --- | --- |
| `--export-previews [dir]` | `previews` | Exports headless PNG state previews and `assets/luixiang.ico`, then exits |
| `--write-ico [path]` | `assets/luixiang.ico` | Writes the multi-resolution Xiang Stag `.ico` file and exits |

## Global Hotkeys

| Shortcut | Identifier | Action |
| --- | --- | --- |
| `Ctrl + Alt + Space` | `HOTKEY_AI` | Opens `Ask Luixiang` inside the notch and focuses text input |
| `Ctrl + Alt + T` | `HOTKEY_OCR` | Launches `ms-screenclip:` and runs local WinRT OCR on the captured `CF_DIB` |

## Local Storage (`%LOCALAPPDATA%\Luixiang`)

| File | Format | Purpose |
| --- | --- | --- |
| `settings.txt` | `key=integer` | Persisted application preferences |
| `water.txt` | `key=value` | Hydration goal, consumed ml, reminder toggle, view mode, and hourly slots (`09..16`) |
| `todo.txt` | `[x]` / `[ ]` lines | Local task list |
| `shelf.txt` | Path lines | Pinned file paths dropped onto the Shelf |
| `ai.key` | DPAPI binary blob | Encrypted Google Gemini API key |

## Persisted `settings.txt` Keys

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `language` | `0 \| 1` | `0` | Interface language (`0=English`, `1=Español`) |
| `startup` | `0 \| 1` | `0` | Registers `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Luixiang` |
| `display` | `i32` | `-1` | Target monitor (`-1` = Main display, `0..` = monitor index) |
| `notch_size` | `0..4` | `0` | Scale preset (`0=Auto`, `1=100%`, `2=115%`, `3=130%`, `4=150%`) |
| `minimal_notch` | `0 \| 1` | `0` | Shrinks idle collapsed pill to `144x30` |
| `mascot` | `0 \| 1` | `1` | Enables idle mascot glow and eye blink |
| `show_clock` | `0 \| 1` | `1` | Displays clock and date beside the status ring |
| `ring_mode` | `0..3` | `0` | Ring next to the clock (`0=Auto`, `1=Water`, `2=To-do`, `3=Off`) |
| `notch_style` | `0..2` | `0` | Surface silhouette (`0=Classic`, `1=Floating`) |
| `glass` | `0 \| 1` | `0` | Translucent dark backdrop with subtle border |
| `glass_tint` | `10..90` | `40` | Opacity percentage used when `glass=1` |
| `open_click` | `0 \| 1` | `0` | Require click instead of hover to expand |
| `page_icons` | `0 \| 1` | `1` | Expand bottom dots into floating dock icons on hover |
| `fast_animation` | `0 \| 1` | `0` | Increases spring and transition speed |
| `motion_blur` | `0 \| 1` | `0` | Adds a soft trail pass during page slides |
| `hide_fullscreen` | `0 \| 1` | `1` | Hides collapsed notch when a fullscreen app is active |
| `sound` | `0 \| 1` | `1` | Plays chime on Pomodoro completion and Water goal reached |
| `lyrics` | `0 \| 1` | `1` | Enables split-view lyrics toggle on Music page |
| `notifications` | `0 \| 1` | `1` | Enables compact notification banners in the notch |
| `notification_preview` | `0 \| 1` | `0` | Shows full notification body text (`0` shows `Preview hidden`) |
| `today_page` | `0 \| 1` | `0` | Toggles Today summary preference |
| `widgets` | `0 \| 1` | `1` | Includes the `Widgets` page in notch navigation |
| `widget_left` | `0..7` | `0` | Left widget slot (`0=This week` .. `7=Weather`) |
| `widget_right` | `0..7` | `4` | Right widget slot (`0=This week` .. `7=Weather`) |
| `world_clock_1` | `0..5` | `0` | First World clock city index |
| `world_clock_2` | `0..5` | `1` | Second World clock city index |
| `countdown_target` | `0..3` | `0` | Countdown widget preset target |
| `todo_ordered` | `0 \| 1` | `0` | Pins pending tasks above completed tasks |
| `week_monday` | `0 \| 1` | `0` | Starts `THIS WEEK` widget on Monday (`1`) or Sunday (`0`) |
| `focus` | `5..90` | `25` | Pomodoro focus duration in minutes |
| `short_break` | `1..30` | `5` | Pomodoro short break in minutes |
| `long_break` | `5..60` | `15` | Pomodoro long break in minutes |
| `shelf_clear` | `0 \| 1` | `0` | Clears `shelf.txt` on startup |
| `clipboard` | `0 \| 1` | `0` | Captures copied clipboard text into Shelf history |
| `clipboard_max` | `5..30` | `5` | Maximum clipboard snippets retained |
| `hud_volume` | `0 \| 1` | `1` | Shows notch banner when master volume changes |
| `hud_caps` | `0 \| 1` | `1` | Shows notch banner when Caps Lock changes |
| `hud_language` | `0 \| 1` | `1` | Shows notch banner when keyboard input language changes |
| `popup_battery` | `0 \| 1` | `1` | Shows Charging popup when AC power changes |
| `popup_wifi` | `0 \| 1` | `1` | Wi-Fi popup preference |
| `popup_bluetooth` | `0 \| 1` | `1` | Shows Headphones popup when a Bluetooth headset connects |
