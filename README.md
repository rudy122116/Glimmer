# Glimmer Desktop 1.0

A Rust desktop shell for Windows x64, with a top bar, tiled windows, wallpaper accents, an app dock and Spotlight. Windows Explorer continues to run. The bar and window layouts target the primary display.

![Glimmer profile chooser](Glimmer-10-Setup.png)

## Install

Close any previous Glimmer instance. Run **Glimmer-Setup-1.0.0-x64.exe**, pick a profile, optionally enable frosted glass, and click **Install Glimmer** or **Update Glimmer**. Keyboard controls are 1–3 to pick a profile, Space for glass, Enter to install and Escape to cancel. The executable is unsigned.

| Profile | Included |
| --- | --- |
| 1 · Top bar | Media, weather, timer, notes, calendar, notifications, performance and control center |
| 2 · Tiling desktop | Profile 1 plus on-demand window tiling and wallpaper-based accents |
| 3 · Full desktop | Profile 2 plus the dock, Spotlight and primary taskbar hiding |

The installer copies Glimmer to %LOCALAPPDATA%\Glimmer\Desktop and adds a Start menu shortcut and a Windows uninstall entry for the current user. Select **Launch Glimmer** from the completion screen or choose Close to launch later. No automatic startup entry is added. An update loads your existing desktop profile. Selecting the same profile keeps its customizations. Other saved bar settings, notes and lyrics stay in place.

## Desktop settings

Right-click the bar or press **Ctrl + Alt + G**. Drag the Settings header to move it. **Profiles** are starting points. You can enable or disable the dock, Spotlight, wallpaper accents and automatic tiling independently in every profile. Selecting another profile resets those switches and restores tiled windows. Your custom app pins and keyboard choices are saved in %LOCALAPPDATA%\Glimmer\personal.json.

### Shortcuts

In **Settings → Shortcuts**, click an action, then press a combination with Ctrl, Alt or Win and a letter, digit, F1–F11 or Space. Shift can be added. Esc cancels recording. If registration fails, Glimmer tries to restore the previous key. **Retry keys** requests registration again. **Fix conflicts** tries alternatives for unavailable actions and saves the ones Windows accepts. It leaves active assignments alone. **Restore defaults** resets all seven primary shortcuts.

![Shortcut editor with illustrative registration results](Glimmer-10-Keys.png)

| Default | Action |
| --- | --- |
| Ctrl + Alt + G | Open or dismiss Settings |
| Ctrl + Alt + Space | Open Spotlight when enabled |
| Ctrl + Alt + T | Arrange windows once |
| Ctrl + Alt + F | Float or retile the focused window |
| Ctrl + Alt + M | Make the focused window the first tile |
| Ctrl + Alt + R | Restore positions and pause automatic tiling |
| Ctrl + Alt + Shift + L | Switch layout and arrange |
| Esc | Cancel recording or dismiss a panel |

The separate **Win + Space** option depends on [Windows shortcut availability](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey). Windows may keep the combination for input switching. Glimmer uses native shortcut registration without intercepting normal keyboard input globally. On keyboards with AltGr, change any Ctrl + Alt shortcuts that interfere with typing.

### Window behavior

1. Open at least two resizable apps on the main monitor. Select **Window tiling** and pick Master, Grid or Columns. Adjust inner and outer spacing and the Master split.
2. Open **Choose windows** to review eligibility. Click a window to keep it floating or return it to the layout for this session. **Arrange now** moves included windows. Maximized windows can be restored first on explicit arrangement. Disable this in **Window behavior** to leave them alone.
3. **Automatic tiling** starts off, including on upgrade from 0.9. Enable it for ongoing layout changes. Switching it off pauses future arrangements. **Restore positions** returns managed windows to their recorded positions and clears temporary exclusions. Dragging a tile with **Drag to float** enabled releases it at its new position.
4. **Tile title bars** adds a strip above each tile with float, minimize, maximize and close buttons. Glimmer preserves native title bars. **Motion** sets transition duration from 0 to 400 ms. Windows animation preferences also apply.

![Tiling controls](Glimmer-10-Tiling.png)

Glimmer arranges up to twelve ordinary windows. Minimized, topmost, fixed-size and dialog windows stay outside the layout. A single window keeps its size unless **Expand a single window** is enabled. Crowded layouts fall back to Grid or skip placement if space is insufficient. Some apps enforce minimum sizes or restrict external changes. Glimmer checks positions after movement and reports mismatches in Window tiling. Normal exit restores eligible windows. A crash can leave windows in their tiled positions.

Glimmer samples the desktop wallpaper locally and uses its most common color group. Supported Windows app frames can take matching caption, text and border colors. Custom title bars and app contents can retain their own styling. **Appearance → Frosted glass** requests Desktop Acrylic for supported Windows 11 builds with a tinted fallback. [Microsoft backdrop documentation](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type).

### Dock and Spotlight

**Dock & Spotlight** controls icon size, spacing, left/center/right alignment, running windows, taskbar visibility and Spotlight. If the dock has no visible items, it releases the primary taskbar.

![Dock settings](Glimmer-10-Dock.png)

**Pinned apps** accepts up to twelve applications in addition to five built-in shortcuts. Click **Pin application** to choose an .exe or .lnk file. Use the arrows to reorder your apps. Right-click a custom pin to move or remove it. Running windows are separate from launchers, so a window can stay visible after unpinning. To show only pins, switch off **Running windows**.

![Example pins](Glimmer-10-Pins.png)

Right-click a running window and choose **Pin this app** when Windows exposes its executable. For apps with launch arguments or a shared host, pin the Start menu shortcut instead. Spotlight searches local Start menu shortcuts, running windows and Glimmer actions. Use **Pin to dock** on an app result, or press Enter to launch. Pinning an app adds a launcher without changing its startup behavior.

The dock shows up to seven running windows per page. Use the arrows or mouse wheel to browse. Click a window to focus or restore it, or click the active window to minimize. Hover for names. App icons load in the background with an initials fallback.

![Spotlight and dock using illustrative data](Glimmer-10-Desktop.png)

### Restore the taskbar or uninstall

**Dock & Spotlight → Hide Windows taskbar** controls primary taskbar visibility. The Full desktop profile turns it on by default. Glimmer starts a small helper to restore the hidden taskbar when the dock is disabled, Glimmer quits, or the main process stops unexpectedly. Additional monitors keep their taskbars. If both processes are terminated together and the taskbar stays hidden, restart Windows Explorer from Task Manager.

Use **Settings → Preferences → Quit Glimmer**, then remove **Glimmer Desktop** from Windows Installed apps. Personal data stays in %LOCALAPPDATA%\Glimmer. The running uninstaller moves its executable to the Windows temporary directory. If you separately registered the optional notification package, unregister it as described below before uninstalling.

## Use the bar

| Click | Action |
| --- | --- |
| Glimmer star | Open the full-screen power menu on the primary display |
| Centered date and clock | Open Dashboard with weather, clock, calendar, account and computer name, uptime, usage and a mini player |
| Track title or artwork | Open Media with circular album art, output-reactive ring, playback, seek and timed lyrics |
| Memory indicator | Open Performance for GPU, CPU and RAM gauges |
| Timer, notes or bell | Open the corresponding tool |
| Speaker or sliders | Open Control center |
| Right-click on the bar | Open Glimmer Settings |
| Click the grid | Customize widgets, presets, clock, playback buttons and lyric timing |
| Cloud or temperature | Edit or retry the weather location |
| Clipboard icon | Open Glimmer’s clipboard history |

The power menu offers Lock, Sleep, Sign out, Restart and Shut down. Each requires a separate confirmation. Press Escape to dismiss the menu. Save your work before signing out, restarting or shutting down. Device power policies can limit the available actions.

Press Escape or click the same bar shortcut to dismiss a panel. Dashboard, Media and Performance are the three primary tabs. Click the month title to return to today, a gauge for details or the large record for the compact player. Smaller displays hide secondary indicators to keep the clock centered.

## Control center

- **Windows mode** switches both system and app color preferences for the current Windows user. Some applications have their own settings or refresh on restart. The separate Glimmer button changes the bar and shell panels. Classic tools retain the dark palette.
- Network shows the active Wi-Fi name when Windows supplies it. The panel falls back to a connection label if the name is unavailable. Network, Bluetooth, Display and Notifications open the corresponding Windows settings. Notifications replaces Capture.
- Click the speaker to mute or use the slider to change Windows volume. Brightness controls the first physical display on the primary monitor through DDC/CI where available. Use Display for unsupported monitors.
- **Clipboard → Start history** listens for new text copies for this session. A dot appears on the sliders icon while recording. Click an entry to copy it, use × to remove it or scroll to older entries. Pause stops collection. Clear all removes the list from Glimmer and leaves the Windows clipboard alone.
- Glimmer keeps up to 30 unique text entries in memory, up to 64 KiB each, and discards the list on exit. It skips common clipboard exclusion markers. Unmarked passwords and private text can still appear. Pause before copying anything sensitive. Recopying an item puts it on the ordinary Windows clipboard, subject to your Windows history and sync preferences.

## Weather

Click Weather, enter a city or a city with a country code such as **Łódź, PL**, and press Enter. Glimmer sends the city to [Open-Meteo geocoding](https://open-meteo.com/en/docs/geocoding-api) and uses the first matching place for [Open-Meteo weather](https://open-meteo.com/). Click the tile again to see the matched place or an error. Save city retries immediately. Normal refresh is every 30 minutes. Failed background refreshes keep the last reading and retry after five minutes. Clear weather removes the saved city and stops refreshes. Weather data by Open-Meteo, licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The preview uses fictional media and sample readings.

## Personalize

- Click the grid and choose Minimal, Balanced or Full. Toggle each widget and use its arrows to change priority. Slot 1 is closest to the right-side controls. Lower priority items collapse to icons or disappear when space runs out. Battery appears on supported hardware.
- Toggle the date, seconds, 12-hour time, track title and artwork, playback buttons, pill backgrounds and compact spacing. The layout is saved in layout.bin. Presets retain your lyric offset.
- Settings → Appearance → Accent and island switches between Top bar and Island. Pick Moon, OLED, Lagoon, Rose, Moss, Ember, Glacier or Plum. Pitch black uses a #000000 base. Choose a fixed accent, Cover to sample artwork, or Theme for the palette default.
- Size changes the bar height and media area width, or the compact island dimensions in Island mode. Panel width and height adjust the classic tools. The new shell panels fit the primary screen automatically.
- Preferences controls Spotify priority, always-on-top, banners, timer sound, Auto lyrics and notification access.

## Music and lyrics

Glimmer reads Windows media sessions and prefers Spotify desktop. Turn off Spotify first for the active Windows session. Click the progress bar to seek. Artwork, playback controls and position depend on what the player exposes. The ring and compact wave follow the peak level of the default Windows multimedia output, including sounds from other apps. It reads a scalar level only, with no microphone access or recording. If metering is unavailable, the wave uses a default amplitude. It stops sampling while hidden or paused.

The renderer targets a 16 ms interval for the wave and circular meter, and 20 ms for the active lyric in Media, the compact player and expanded lyrics. Between full repaints it updates just those regions. The playback clock accounts for delayed samples, smooths small differences and follows larger seeks. Use **Top bar → Lyric timing** for a global offset in 100 ms steps up to three seconds either way. Plus advances the highlight. Reset restores zero. Actual frame rates depend on the Windows timer and system load.

**Auto lyrics is enabled by default.** With a title and artist available and no local timed file, Glimmer sends those two fields to [LRCLIB](https://lrclib.net/docs) over HTTPS. This applies to media sessions beyond Spotify. Turn Auto lyrics off in Preferences to stop automatic requests. Search performs a manual lookup. Match selection uses normalized title, artist and the closest reported duration within 4.5 seconds when known. There is no guarantee of a timed match. Results stay in memory. There is no Spotify login or audio upload.

To correct a mistimed song, choose **Sync line** in Media and click the visible line just as it starts. The offset is saved locally by title and artist. The minus and plus buttons adjust the song by 100 ms. Reset clears just the song adjustment, leaving the global offset in place. A fixed adjustment cannot correct lyrics from a different recording or inconsistent line timestamps.

A tinted row highlights the active lyric. The line changes at its timestamp. The moving highlight estimates progress between line timestamps, so it may differ from the sung word timing. Use Expand lyrics in Media or click a lyric in the classic player. Click a line in Media or the expanded lyrics to seek. The player must support accurate timeline reporting. In the classic player use × to clear lyrics for this track, then choose .lrc file for your own UTF-8 timed text. Imported files are copied locally. Clearing removes the copy, leaving the original intact. The bundled Manrope font has limited coverage for non-Latin scripts.

## Hardware

Dashboard, Performance and Hardware sample Windows CPU load, physical RAM and GPU engine performance counters approximately every two seconds while open. GPU shows the busiest engine aggregated across processes. Drivers without these counters show a dash. The first CPU sample can take a refresh. Temperature values are the hottest reported CPU and GPU sensors, in Celsius, not historical peaks.

For temperatures run [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) with its WMI provider available before opening Hardware. Reopen the tab if the provider starts later. Glimmer does not install drivers or elevate privileges. Missing sensors are labeled. Preview readings are simulated.

## Windows alerts

For optional system notifications, close Glimmer and keep its folder in a stable local location. If your PC supports development package registration, run Register.cmd once, then launch Glimmer from Start. The script registers the local manifest for the current user. The portable app still works if registration is unavailable.

Choose Allow notifications in Inbox and approve the Windows prompt only if comfortable with Glimmer reading private messages. The listener polls Notification Center and may miss brief alerts. It shows the latest 50 items in memory. Clearing the inbox leaves Windows alerts alone. Stop listening disables collection. To unregister the development package, quit and use PowerShell after backing up any notes.

    Get-AppxPackage -Name Glimmer.LocalOverlay | Remove-AppxPackage

## Local data

Settings, the optional weather city, the autosaving note and imported timed files live in %LOCALAPPDATA%\Glimmer. Windows may redirect packaged app data. Back up notes before changing launch modes. The timer stops on exit. The calendar starts on Monday. Click the month header to return to today.

## Build and verification

With Rust 1.89 or later, MSVC build tools and Windows SDK installed, use a Visual Studio developer command prompt.

    cargo fmt --check
    cargo test --release --locked
    cargo build --release --locked
    copy target\release\glimmer.exe glimmer.exe
    cargo build --release --locked --features installer
    copy target\release\glimmer.exe Glimmer-Setup-1.0.0-x64.exe

The default build runs as a portable app. The installer feature adds self-installation when run outside the installed location. The previews use the Rust renderer and simulated data. To regenerate them set GLIMMER_DESKTOP_PREVIEW=1 and run the tests. The PNGs are written to the parent folder.

Setup, uninstallation, taskbar recovery, window tiling, DWM appearance and hotkeys require verification on a Windows desktop. The Windows release was cross-compiled for x86_64-pc-windows-gnu. Automated tests cover shortcut conflicts, profile migration, pin pagination, title controls, window geometry, synthetic timed text, lookup matching, calendar math, settings migration, sizes, wave continuity, lyric progression, pixel alignment at different DPI scales, weather parsing, clipboard limits, bar priorities and power confirmation targets. AppBar placement, power actions, clipboard events, control center integrations, weather, live playback, endpoint metering, notification permissions, LRCLIB requests and WMI readings still need a Windows desktop smoke test.

Manrope is distributed under the SIL Open Font License in assets/OFL.txt.
