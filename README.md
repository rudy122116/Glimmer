# Glimmer 1.2

A Windows x64 status bar and keyboard launcher built in Rust. Glimmer leaves the Windows taskbar and your application layouts alone.

![Status bar and Spotlight with sample results](Glimmer-12-Spotlight.png)

## Install or update

Quit the previous Glimmer instance. Run **Glimmer-Setup-1.2.0-x64.exe**, optionally enable frosted glass, and choose **Install Glimmer** or **Update Glimmer**. Select **Launch Glimmer** when setup finishes. The unsigned installer adds a Start menu shortcut and installs under %LOCALAPPDATA%\Glimmer\Desktop for the current user. Setup keeps existing notes and reads previous appearance preferences. The new shortcut set starts with Alt + Space on upgrade from 1.0.

![Single-screen installer](Glimmer-12-Setup.png)

## Spotlight

Press **Alt + Space** to open or dismiss Spotlight. It opens by shortcut only. Use Tab or Shift + Tab to change category, ↑ and ↓ to select, Enter to act, Esc to dismiss and Ctrl + U to clear the query. Page Up, Page Down, Home, End and the mouse wheel also work.

| Type in All | What happens |
| --- | --- |
| `firefox` | Search Start menu shortcuts, running windows and Glimmer tools. Apps uses Windows shortcut icons when available. |
| `= (18 + 2) * 4` | Preview 80 locally. Press Enter to copy. Also supports powers, percentages, pi and sqrt. |
| `tr en:pl good morning` | Press Enter to send the phrase and language pair to [MyMemory](https://mymemory.translated.net/doc/spec.php). Press Enter again to copy the translation. A second result opens Google Translate. |
| `yt watercolor` | Open YouTube results in the default browser. |
| `web weather Kraków` | Open Google results in the default browser. |
| `file invoice pdf` | Find names containing both terms, then press Enter to reveal a match in File Explorer. |

Typing a Spotlight query stays local. Only choosing a web or translation action sends the query to the selected service. Use two- or three-letter language codes. A single target code assumes English as the source, as in `tr fr hello`. Translation requires a connection and is subject to service limits. Avoid sending sensitive text.

The Files tab searches filenames after two characters in the Windows Desktop, Documents, Downloads, Pictures, Music and Videos folders. The search stops at 100 matches or 40,000 entries. Hidden and system entries, links, reparse points, dot folders, node_modules and target are skipped. The app searches Start menu .lnk shortcuts at launch. Restart Glimmer after installing a new app to refresh the list.

Click the gear or right-click the bar to enter Settings. Under **Spotlight & keys**, select an action and press a new combination. If Alt + Space is unavailable, choose another shortcut, retry registration or use **Fix conflicts**.

| Shortcut | Action |
| --- | --- |
| Alt + Space | Spotlight |
| Ctrl + Alt + G | Settings |
| Ctrl + Alt + Shift + M | Media |
| Ctrl + Alt + Shift + C | Control center |

## Uninstall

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
| Gear | Open Glimmer Settings |
| Right-click the status bar | Open Settings |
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

![Widgets in Settings](Glimmer-12-Widgets.png)

- **Settings → Motion** lets you preview transitions, change their duration or turn them off. Panel entrances, selection changes and switches follow Windows animation preferences. Efficiency mode lowers the frame rate.
- Open **Settings → Widgets** and choose Minimal, Balanced or Full. Toggle each widget and use its arrows to change priority. Slot 1 is closest to the right-side controls. Lower priority items collapse to icons or disappear when space runs out. Battery appears on supported hardware.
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
    copy target\release\glimmer.exe Glimmer-Setup-1.2.0-x64.exe

The default build runs as a portable app. The installer feature adds self-installation when run outside the installed location. The previews use the Rust renderer and simulated data. Windows supplies app icons at runtime. The previews show the fallback icon. To regenerate them set GLIMMER_DESKTOP_PREVIEW=1 and run the tests. The PNGs are written to the parent folder.

The Windows x64 build was cross-compiled. Automated tests cover the renderer, Spotlight commands, local file matching, motion, search categories and ranking, keyboard defaults, settings migration, media timing, weather parsing and bar layouts. Live Windows integrations and setup require a Windows desktop to verify.
