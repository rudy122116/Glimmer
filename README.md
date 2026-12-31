# Glimmer 0.4

A small Rust desktop island for Windows 10 (2004 or newer) and Windows 11, x64.

![Sample screens with illustrative hardware values](Glimmer-0.4.png)

## First launch

If you have the Windows build, extract it, quit the previous overlay and run glimmer.exe. If you downloaded the GitHub source, use the build instructions below. The executable is unsigned. No installer is needed for music, lyrics, notes, calendar, focus timer or Hardware. The old Glimmer settings format is migrated on load.

Click the island to expand. Press Escape or the down arrow to collapse. Right-click the background or use the sliders icon for settings. Quit is in Preferences. The notes text box has its own editing menu.

## Personalize

- Appearance includes Moon, OLED, Lagoon, Rose, Moss, Ember, Glacier and Plum. Select Pitch black for a #000000 base. Choose a fixed accent, Cover to sample artwork, or Theme for the palette default.
- In Size, change the island width (184–520), island height (44–96), panel width (432–720) and panel height (358–548) separately. Values are logical pixels before Windows scaling. On narrow islands the track text hides. The expanded controls scale uniformly and stay centered within the selected bounds. Transient alerts use their own 384 × 66 layout.
- Preferences controls Spotify priority, always-on-top, banners, timer sound, Auto lyrics and notification access.

## Music and lyrics

Glimmer reads Windows media sessions and prefers Spotify desktop. Turn off Spotify first for the active Windows session. Click the progress bar to seek. Artwork, playback controls and position depend on what the player exposes. The wave follows the peak level of the default Windows multimedia output, including sounds from other apps. It reads a scalar level only, with no microphone access or recording. If metering is unavailable, the wave uses a default amplitude. It stops sampling while hidden or paused.

The renderer targets a 16 ms interval for wave motion and 32 ms for the lyric sweep. Between full repaints it updates just those regions. Actual frame rates depend on the Windows timer and system load.

**Auto lyrics is enabled by default.** With a title and artist available and no local timed file, Glimmer sends those two fields to [LRCLIB](https://lrclib.net/docs) over HTTPS. This applies to media sessions beyond Spotify. Turn Auto lyrics off in Preferences to stop automatic requests. Search performs a manual lookup. Match selection uses normalized title, artist and the closest reported duration within 4.5 seconds when known. There is no guarantee of a timed match. Results stay in memory. There is no Spotify login or audio upload.

A bright rail and tinted row mark the current lyric in both views. The line changes at its timestamp. The moving highlight estimates progress between line timestamps, so it may differ from the sung word timing. Click a lyric to expand the scrolling view and click a line there to seek. The player must support accurate timeline reporting. Use × to clear lyrics for this track, then choose .lrc file for your own UTF-8 timed text. Imported files are copied locally. Clearing removes the copy, leaving the original intact. The bundled Manrope font has limited coverage for non-Latin scripts.

## Hardware

The Hardware tab samples Windows CPU load, physical RAM and GPU engine performance counters approximately every two seconds while open. GPU shows the busiest engine aggregated across processes. Drivers without these counters show a dash. The first CPU sample can take a refresh. Temperature values are the hottest reported CPU and GPU sensors, in Celsius, not historical peaks.

For temperatures run [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) with its WMI provider available before opening Hardware. Reopen the tab if the provider starts later. Glimmer does not install drivers or elevate privileges. Missing sensors are labeled. Preview readings are simulated.

## Windows alerts

For optional system notifications, close Glimmer and keep its folder in a stable local location. If your PC supports development package registration, run Register.cmd once, then launch Glimmer from Start. The script registers the local manifest for the current user. The portable app still works if registration is unavailable.

Choose Allow notifications in Inbox and approve the Windows prompt only if comfortable with Glimmer reading private messages. The listener polls Notification Center and may miss brief alerts. It shows the latest 50 items in memory. Clearing the inbox leaves Windows alerts alone. Stop listening disables collection. To unregister the development package, quit and use PowerShell after backing up any notes.

    Get-AppxPackage -Name Glimmer.LocalOverlay | Remove-AppxPackage

## Local data

Settings, the autosaving note and imported timed files live in %LOCALAPPDATA%\Glimmer. Windows may redirect packaged app data. Back up notes before changing launch modes. The timer stops on exit. The calendar starts on Monday. Click the month header to return to today.

## Build and verification

With Rust 1.89 or later, MSVC build tools and Windows SDK installed, use a Visual Studio developer command prompt.

    cargo fmt --check
    cargo test --release --locked
    cargo build --release --locked
    copy target\release\glimmer.exe glimmer.exe

The local build was cross-compiled for x86_64-pc-windows-gnu. Automated tests cover synthetic timed text, lookup matching, calendar math, settings migration, sizes, wave continuity, lyric progression and pixel alignment at different DPI scales. Live playback, endpoint metering, notification permissions, LRCLIB requests and WMI readings still need a Windows desktop smoke test.

Manrope is distributed under the SIL Open Font License in assets/OFL.txt.
