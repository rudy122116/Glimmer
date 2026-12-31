# Glimmer 0.6

A Rust desktop bar with a dashboard, media player and performance monitor for Windows 10 (2004 or newer) and Windows 11, x64.

![Sample screens with illustrative hardware values](Glimmer-0.6.png)

## First launch

If you have the Windows build, extract it, quit the previous overlay and run glimmer.exe. If you downloaded the GitHub source, use the build instructions below. The executable is unsigned. No installer is needed for music, lyrics, notes, calendar, focus timer or Hardware. The old Glimmer settings format is migrated on load.

Glimmer starts as a top bar on the primary display. It asks Explorer to reserve the top edge using Windows AppBar, so maximized windows can use the space beneath it. The regular Windows taskbar stays in place. If registration fails the bar operates as an overlay.

## Use the bar

| Click | Action |
| --- | --- |
| Glimmer star | Open the full-screen power menu on the primary display |
| Centered date and clock | Open Dashboard with weather, clock, calendar, account and computer name, uptime, usage and a mini player |
| Track title or artwork | Open Media with circular album art, output-reactive ring, playback, seek and timed lyrics |
| Memory indicator | Open Performance for GPU, CPU and RAM gauges |
| Timer, notes or bell | Open the corresponding tool |
| Speaker or sliders | Open Control center |
| Right-click on the bar or click the grid | Customize widgets, presets, clock, playback buttons and lyric timing |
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

- Right-click the bar and choose Minimal, Balanced or Full. Toggle each widget and use its arrows to change priority. Slot 1 is closest to the right-side controls. Lower priority items collapse to icons or disappear when space runs out. Battery appears on supported hardware.
- Toggle the date, seconds, 12-hour time, track title and artwork, playback buttons, pill backgrounds and compact spacing. The layout is saved in layout.bin. Presets retain your lyric offset.
- Right-click → Settings → Appearance switches between Top bar and Island. Pick Moon, OLED, Lagoon, Rose, Moss, Ember, Glacier or Plum. Pitch black uses a #000000 base. Choose a fixed accent, Cover to sample artwork, or Theme for the palette default.
- Size changes the bar height and media area width, or the compact island dimensions in Island mode. Panel width and height adjust the classic tools. The new shell panels fit the primary screen automatically.
- Preferences controls Spotify priority, always-on-top, banners, timer sound, Auto lyrics and notification access.

## Music and lyrics

Glimmer reads Windows media sessions and prefers Spotify desktop. Turn off Spotify first for the active Windows session. Click the progress bar to seek. Artwork, playback controls and position depend on what the player exposes. The ring and compact wave follow the peak level of the default Windows multimedia output, including sounds from other apps. It reads a scalar level only, with no microphone access or recording. If metering is unavailable, the wave uses a default amplitude. It stops sampling while hidden or paused.

The renderer targets a 16 ms interval for the wave and circular meter, and 20 ms for the active lyric in Media, the compact player and expanded lyrics. Between full repaints it updates just those regions. The playback clock accounts for delayed samples, smooths small differences and follows larger seeks. Use **Top bar → Lyric timing** for a global offset in 100 ms steps up to three seconds either way. Plus advances the highlight. Reset restores zero. Actual frame rates depend on the Windows timer and system load.

**Auto lyrics is enabled by default.** With a title and artist available and no local timed file, Glimmer sends those two fields to [LRCLIB](https://lrclib.net/docs) over HTTPS. This applies to media sessions beyond Spotify. Turn Auto lyrics off in Preferences to stop automatic requests. Search performs a manual lookup. Match selection uses normalized title, artist and the closest reported duration within 4.5 seconds when known. There is no guarantee of a timed match. Results stay in memory. There is no Spotify login or audio upload.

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

The Windows release was cross-compiled for x86_64-pc-windows-gnu. Automated tests cover synthetic timed text, lookup matching, calendar math, settings migration, sizes, wave continuity, lyric progression, pixel alignment at different DPI scales, weather parsing, clipboard limits, bar priorities and power confirmation targets. AppBar placement, power actions, clipboard events, control center integrations, weather, live playback, endpoint metering, notification permissions, LRCLIB requests and WMI readings still need a Windows desktop smoke test.

Manrope is distributed under the SIL Open Font License in assets/OFL.txt.
