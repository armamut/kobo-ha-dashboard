# Kobo HA Dashboard

[![CI](https://github.com/armamut/kobo-ha-dashboard/actions/workflows/ci.yml/badge.svg)](https://github.com/armamut/kobo-ha-dashboard/actions/workflows/ci.yml)

A touch-friendly [Home Assistant](https://www.home-assistant.io/) dashboard for Kobo e-readers. It runs on the Kobo itself, with no extra apps or launchers needed, and comes with a desktop setup tool that builds your dashboard from your Home Assistant and installs it over USB.

[Türkçe README](README.tr.md)

<p align="center">
  <img src="docs/images/dashboard-portrait.png" width="380" alt="Dashboard on a Kobo Clara Colour">
  &nbsp;
  <img src="docs/images/dashboard-landscape.png" width="470" alt="Landscape layout">
</p>

## Features

- **Made for e-ink:** large type for 300 ppi screens, saturated colours that survive the Kaleido colour filter, and partial refreshes that only redraw what changed.
- **Cards:** lights, switches, locks, fans, thermostats (with +/- buttons), sensors with 24-hour graphs (door, motion and other binary sensors and locks read *Open / Closed*, *Detected / Clear* and so on, with optional `state_on` / `state_off` overrides), sensor grids, media players, weather with forecast, scene/script/service buttons (including custom `service` and `data` payloads such as `remote.send_command`), robot vacuums (start/pause, dock, stop and battery), blinds and other covers (open, stop, close and position), progress bars (a print or a wash, with the time it ends), status strips (many entities at a glance), breakdown rings (how a total splits between devices), thermostats with a graph of room and target temperature and when they heated, calendars (an agenda of several calendars, or the week as a timetable), to-do lists (tap an item to tick it off in Home Assistant), section headings, charts of Home Assistant's statistics (bars, horizontal bars or a line, over hours or days), and pictures: from `image` and `camera` entities, or a file of your own added in the setup tool.
- **Setup tool:** connect Home Assistant, get a starter dashboard generated from your areas, or import an existing Lovelace dashboard and let its cards be translated to native ones. Lay it out on a grid in a drag-and-drop designer with a live, pixel-exact preview, and install with one click.
- **13 languages:** English, Türkçe, Deutsch, Français, Español, Italiano, Nederlands, Português, Polski, Русский, Українська, 日本語 and 简体中文, for both the dashboard and the setup tool. The setup tool asks for your language when it first opens.
- **Portrait or landscape**, and four themes: colour, high-contrast black & white, warm paper, and dark.
- **New versions:** once a day the dashboard and the setup tool look for a new release and show its notes; skip one you don't want (see [Updates](#updates)).
- **Safe exit:** the Kobo's reading software is paused while the dashboard runs and resumed afterwards. Tap the exit icon to go back to your books. Connecting the Kobo to a computer also returns to the reader, so it can offer to connect; a plain charger doesn't.

<p align="center">
  <img src="docs/images/setup-design.png" width="860" alt="The setup tool">
</p>

## Supported devices

| Device | Status |
|---|---|
| Kobo Clara Colour | ✅ Tested |
| Kobo Clara BW, Libra Colour, Elipsa 2E (MediaTek) | 🟡 Should work, untested |
| Kobo Libra 2 | ✅ Tested by [@Luca2103](https://github.com/Luca2103) ([#8](https://github.com/armamut/kobo-ha-dashboard/pull/8)) and [@truburt](https://github.com/truburt) ([#11](https://github.com/armamut/kobo-ha-dashboard/pull/11)) |
| Older Kobos (NXP i.MX: Clara HD, Clara 2E, Libra H2O, Sage, Forma, Elipsa) | 🟡 Experimental |
| Kobo Glo | ✅ Tested by [@dikkechill](https://github.com/dikkechill) ([#1](https://github.com/armamut/kobo-ha-dashboard/issues/1)) |
| Kobo Aura | ✅ Tested by [@digt100](https://github.com/digt100) ([#2](https://github.com/armamut/kobo-ha-dashboard/issues/2)), touch by [@suzakuprod](https://github.com/suzakuprod) ([#5](https://github.com/armamut/kobo-ha-dashboard/issues/5)) |
| Kobo Nia | ✅ Tested by [@qpeten](https://github.com/qpeten) ([#4](https://github.com/armamut/kobo-ha-dashboard/issues/4)) |
| Kobo Touch (N905C) | ✅ Tested by [@szab0lcs](https://github.com/szab0lcs) ([#7](https://github.com/armamut/kobo-ha-dashboard/issues/7)) |
| Kobo Mini | ✅ Tested by [@Fil-ibert](https://github.com/Fil-ibert) on firmware 4.26.16704 ([#17](https://github.com/armamut/kobo-ha-dashboard/issues/17)) |
| Other oldest Kobos (Aura HD, Glo HD) | 🟡 Experimental, untested |
| Tolino Shine 5, Shine Color, Vision Color (Kobo-based) | 🟡 Experimental |

The setup tool recognises these models automatically when they are connected: Clara Colour, Clara BW, Libra Colour, the Tolino models, and the older Glo, Aura, Nia, Glo HD, Aura HD, Aura H2O, Touch and Mini. Others can be picked from the **Kobo model** list. The model sets the preview size. On the device itself, the dashboard always uses the real screen resolution, so a wrong choice doesn't break anything.

If you try it on another model, please open an issue with your `dashboard.log` (see [Troubleshooting](#troubleshooting)).

## Quick start

1. **Download** the package for your computer from the [Releases](../../releases) page and unzip it.
2. **Run the setup tool:** start `kobo-ha-dashboard` (`kobo-ha-dashboard.exe` on Windows). It opens in your browser at `http://localhost:3000` and asks for your language first. You can change it later from the menu at the top right.
   - **macOS:** the app is not signed. Right-click it, choose **Open**, then confirm. Alternatively, run `xattr -d com.apple.quarantine kobo-ha-dashboard` in Terminal.
   - **Windows:** if SmartScreen warns you, click **More info**, then **Run anyway**.
3. **Follow the three steps:**
   1. **Connect:** enter your Home Assistant URL and a long-lived access token (your HA profile → **Security** → **Long-lived access tokens**). The **?** next to the token field walks you through it and opens the right page in your Home Assistant. Pick a language, orientation and theme, then click **Create from Home Assistant**.
   2. **Design:** the page fills the window, with the cards you can add on the left (drag one onto the page, or click it) and the selected card's (or the page's) settings on the right. Right-click a card to duplicate it, change its type, move it to another page, set it to its natural or smallest size, or delete it; drag the page tabs to reorder them. Each page is a grid: drag cards to place them anywhere on it, drag an edge or corner to resize them (a small card shows less, down to an icon and a value), and choose how many columns and rows the page has. Add a blank page, a page with all your lights (thermostats, blinds, switches), or import a Lovelace dashboard from the **+** next to the page tabs; cards that don't fit wait beside the page. **Preview** (or the P key) shows the page exactly as the Kobo will, also in grayscale or asleep; taps work there (lights toggle, tabs switch, the light button dims the screen) without reaching Home Assistant.
   3. **Install:** connect the Kobo with USB, tap **Connect** on the Kobo, and click **Install**. If the Kobo doesn't have [NickelMenu](#about-nickelmenu) yet, the button reads **Install NickelMenu and dashboard** and does both.
4. Click **Quit** (top right) to close the setup tool. You can choose to save your changes or quit without saving.

> **Nothing is written until you click Save.** Changes show up in the preview right away, but your config file only changes when you click **Save** (or install to a Kobo). **Undo/Redo** (Ctrl+Z / Ctrl+Shift+Z, or ⌘ on a Mac) step through this session's edits, and **History** can discard unsaved changes or bring back one of the last 20 saved versions.
5. Eject the Kobo (the setup tool's **Eject** button next to it does this). If NickelMenu was just added, the Kobo installs it and restarts by itself; otherwise restart it. Open the menu at the bottom right of the home screen and choose **Home Dashboard**. You can change this name in step 3.

> **Use an address the Kobo can reach.** The Kobo cannot resolve `.local` names (mDNS), so use Home Assistant's IP address, for example `http://192.168.1.10:8123`. The setup tool warns you and suggests the IP. Giving Home Assistant a fixed IP (a DHCP reservation in your router) keeps it from changing.

## About NickelMenu

Kobo e-readers can't run third-party apps on their own. The dashboard is started from a menu entry added by [NickelMenu](https://pgaskin.net/NickelMenu/) ([source](https://github.com/pgaskin/NickelMenu)), a small, widely used open-source add-on by Patrick Gaskin. Many people already have it, for example from KOReader or Cobalt.

- **What gets installed:** a single update package (`KoboRoot.tgz`, or `Kobo.tgz` on Kobo software 5.x/6.x) is copied into the Kobo's `.kobo` folder. That is the Kobo's own update mechanism: on the next restart it unpacks the add-on (`libnm.so`). Your books, settings and Kobo account are not touched, and nothing is jailbroken.
- **The setup tool does it for you:** it picks the release for the Kobo's software, downloads it from GitHub, checks it against a pinned SHA-256 checksum, and never overwrites a different update package that is already waiting.
  - Kobo software **4.6 to 4.x:** the official NickelMenu **v0.6.0**.
  - Kobo software **5.x and 6.x:** the official release doesn't support these yet, so the tool installs [Nico Verbruggen's NickelMenu fork](https://github.com/nicoverbruggen/NickelMenu/releases/tag/fork-v1.2) (**fork v1.2**, its Qt6 build). It is unofficial, built from the same source and checked against Kobo software 6.0.279225; the dashboard has been tested with it on a Clara Colour.
  - Older or newer software: the setup tool says it isn't supported.
- **Kobo updates remove NickelMenu.** After an update the dashboard's entry is gone from the menu: run the setup tool again and install NickelMenu. The tool notices when the Kobo software changed since the dashboard was last started from the menu and shows **NickelMenu may be gone**; otherwise it shows **NickelMenu installed** when it finds `.adds/nm/doc`.
- **Removing it:** create an empty file named `uninstall` in `.adds/nm/` on the Kobo and restart it. NickelMenu also removes itself if it ever causes a crash at startup.

If you prefer to install it by hand, follow the [official instructions](https://pgaskin.net/NickelMenu/).

## Using the dashboard

- Tap a card to toggle it. Thermostats have **−** and **+** buttons, media players have playback controls.
- Tabs at the top switch pages. The **refresh** button reloads states, and tapping the weather card does the same.
- The **light** button switches the Kobo's frontlight on or off. In the setup tool you can also have the light turn off automatically after a period without taps (30 seconds to 10 minutes), which saves a lot of battery on a desk; a tap brings it back. The original brightness is restored when you leave the dashboard.
- The **eye** button keeps the Kobo awake: while it is on (filled dark, an open eye) there is no sleep mode and the light doesn't turn off by itself, whether the light is on or off. Tap it again to go back to normal. The power button still puts the Kobo to sleep and switches it off, and it is off again the next time you open the dashboard, so it can't be forgotten on. It only appears when sleep mode or the light auto-off is set, and by default not on 6" Kobos held upright (Glo, Aura, Nia...), whose top bar is full; the setup tool can show or hide it everywhere.
- The **exit** button (top right) returns to the Kobo reader. The **power button** puts the dashboard to sleep when sleep mode is on; while charging, with Bluetooth on or with sleep mode off it switches the light off and on.
- The status line shows **Live** with the time of the last update, **Offline**, or **Demo mode** (no token configured). The screen is updated once a minute by default; the **refresh** button updates it at once.
- When a new version is out, a button with a dot appears in the header: it shows the release notes, and can skip that version.

## Battery life

The Kobo itself normally sleeps whenever you aren't reading; while the dashboard is open it would stay fully awake. Three things keep that in check:

- **Always on:** Home Assistant pushes changes over its WebSocket API instead of the dashboard downloading every entity once a minute. The screen is only redrawn at each update, once a minute by default, and only if something visible changed; right after a tap, changes show at once. To save more, set a longer interval (*Update the screen every* in the setup tool, `home_assistant.update_interval_secs` in `config.yaml`) and hide the clock (*Clock: Hidden*, `theme.show_clock: false`), which would otherwise change every minute. The Wi-Fi chip may power-save between packets, and only one CPU core is used. Weather forecasts and graph history are fetched every 30 minutes.
- **Sleep mode (optional):** after a period without taps (5 minutes to 1 hour, set in the setup tool), the Kobo suspends to RAM like it does when you close a book. The screen keeps showing the dashboard, with a note in place of the page tabs ("Sleep mode · Next update 22:57 · Press the power button to wake the dashboard"). It wakes on its own every 5 minutes to 1 hour to refresh the data, then goes back to sleep. Press the power button to use the dashboard again.
- **Night hours (optional):** set a time window in the setup tool (for example 23:00 to 07:00) and the Kobo sleeps right away when it starts, even with sleep mode set to **Never**. At night it wakes only every 1 to 6 hours to refresh, and once more when the night ends, so the screen is fresh in the morning. After the power button wakes it at night, it goes back to sleep 2 minutes after the last tap.

Sleep mode switches Wi-Fi off before suspending (suspending with Wi-Fi on can crash Kobo kernels) and reconnects with the networks you saved in the Kobo's settings when it wakes. It never suspends while the Kobo is plugged in, because that hangs MediaTek-based Kobos. It also doesn't suspend while **Bluetooth** is on in the Kobo's settings: on firmware 6.0 that crashes the Wi-Fi/Bluetooth chip, and Wi-Fi stays gone until a restart. The light still goes off after a while and the power button switches it, but the battery runs down faster; switch Bluetooth off to use sleep mode. Wi-Fi chips that need special handling (NXP "moal", used in some newer models) are not supported yet; the dashboard then simply stays awake.

When the battery reaches 3% without a charger (`battery_critical_percent` in `config.yaml`, 0 turns this off), the dashboard replaces the screen with "Battery empty" and suspends, even if sleep mode is off. E-ink keeps the message without power. It checks for a charger every 5 minutes and whenever the power button is pressed, and comes back by itself once the Kobo is plugged in.

**Battery level in Home Assistant (optional):** turn on *Send the Kobo's battery level to Home Assistant* in the setup tool, and the dashboard writes it to a sensor (`sensor.kobo_battery` by default, with a `charging` attribute), for example for an automation that switches a smart plug on at 20% and off at 85%. It is sent when the level changes (at least every 10 minutes), right after the cable goes in or out, before "Battery empty", and in sleep mode at each wake-up. The token must belong to an admin user. Home Assistant forgets such a sensor when it restarts, until the next update.

## Updates

Once a day the dashboard (when Wi-Fi is up) and the setup tool ask GitHub for the latest release. Only a plain client name goes with the request, nothing about you or your Home Assistant. When a newer version is out:

- the setup tool shows a bar with the release notes and a **Download** button for your system's package;
- the Kobo shows a button in the header that opens the notes.

Both can **skip this version**: it is not offered again, though a later one is. To install, download the new package, run its setup tool and install to the Kobo as before; your settings stay. Turn the check off with *Look for new versions* in the setup tool, or `updates.check: false` in `config.yaml`.

## Languages

The language is set in the setup tool, or with `theme.language` in `config.yaml`. Dates, weather conditions, device states and number formats follow the chosen language.

Chinese and Japanese need an extra font (Noto Sans SC / JP, about 8 MB). The setup tool downloads it once and copies it to the Kobo during installation.

### Adding or improving a translation

Translations live in two places, one YAML file per language in each:

- [`lang/`](lang/): text shown on the Kobo (dates, states, weather…)
- [`lang/setup/`](lang/setup/): the setup tool's interface

To add a language:

1. Copy `lang/en.yaml` to `lang/<code>.yaml` and `lang/setup/en.yaml` to `lang/setup/<code>.yaml`, then translate the values. Keep `{placeholders}` and HTML tags as they are.
2. Add both files to the `BUILTIN` and `SETUP_BUILTIN` lists in `src/i18n.rs`.
3. Run `cargo test`. A test fails if a key from the English file is missing, an unknown key was added, or a placeholder was lost.

Tip: open the setup tool with `?lang=<code>` (for example `http://localhost:3000/?lang=de`) to check a translation quickly.

You can also override strings without rebuilding: put a file such as `de.yaml` with only the keys you want to change into `.kobo-ha/lang/` on the Kobo.

## Configuration

The setup tool writes `config.yaml` for you. If you prefer editing it by hand, [`config.example.yaml`](config.example.yaml) documents every option and card type. On the Kobo, the file lives at `.kobo-ha/config.yaml`. The setup tool's **Load its config** button reads it back for editing.

## Troubleshooting

- **Log file:** each start writes `.kobo-ha/dashboard.log` on the Kobo (the previous run is kept as `dashboard.log.old`). It shows the screen format, the e-ink refresh method and the touch device that were detected. A log over 1 MB is moved to `dashboard.log.old` and started again, so the two never take more than about 2 MB; the setup tool's install step can delete the old logs.
- **The Kobo freezes and then reboots:** Kobo firmware has a watchdog (`sickel`) that restarts the device when the reading app stops responding. The launcher pauses it together with the reading app. If you see this, reinstall with the setup tool to get the current launcher.
- **The picture is rotated or upside down:** set `device.fb_rotation` to `0`, `90`, `180` or `270`.
- **Taps land in the wrong place:** adjust `swap_touch_xy`, `invert_touch_x` and `invert_touch_y`. The log lists every tap with its screen position and what it hit (`Tap at (973, 475) -> Some(…)`), so you can see which way the axes are off.
- **The clock is wrong:** the setup tool writes the timezone of the computer it runs on into `.kobo-ha/launch.sh` as a POSIX `TZ` rule (`<+01>-1<+02>-2,M3.5.0/2:00,M10.5.0/3:00` for Central Europe), and the launcher hands it to the dashboard. A POSIX rule needs no timezone database on the device and follows daylight saving, unlike a fixed offset. The numbers count the hours *west* of Greenwich, so Central Europe is `-1` in winter and `-2` in summer; edit that line for another zone, or set `TZ` in the NickelMenu item. A value in `theme.utc_offset` (the setup tool's **Use mine** button) is a fixed offset that wins over the rule and is an hour off after the next clock change, so leave the field empty unless you want to pin one. Older versions of the setup tool filled that field in by themselves; it now empties a value equal to the computer's offset, so reinstalling with the setup tool is enough to switch to the rule. The Kobo keeps its system clock in UTC and Nickel never exports its zone, which is why a clock in a NickelMenu `cmd_output` item or in NickelClock shows an hour less in winter and two in summer.
- **"Offline":** check the URL from another device on the same Wi-Fi. If Home Assistant sits behind a reverse proxy or Cloudflare, HTTPS usually runs on the default port, so leave out `:8123`.
- **Battery drains fast:** turn on sleep mode (see [Battery life](#battery-life)), or keep the Kobo on a charger if you use it as a wall panel. The log records the battery level every 10 minutes, so you can compare settings.
- **Sleep mode doesn't start:** the log says why (`Sleep mode: unavailable, …`). It never sleeps while the Kobo is plugged in, by design. If the Kobo hangs while asleep, hold the power button for about 15 seconds to restart it, set sleep mode to **Never**, and please open an issue with `dashboard.log.old`.

## Building from source

Requirements: [Rust](https://rustup.rs/). For the Kobo build you also need [zig](https://ziglang.org/) and `cargo install cargo-zigbuild`.

```bash
cargo run                      # setup tool (opens the browser)
cargo run -- --simulator       # interactive simulator at http://localhost:3000
cargo test                     # unit tests, including translation completeness
./deploy/build-kobo.sh         # ARMv7 build for the Kobo
./deploy/install.sh            # copy the build + ./config.yaml to a connected Kobo
```

When run from the project folder, the setup tool picks up the ARM build from `target/armv7-unknown-linux-musleabihf/release/` automatically. `cargo run` does not rebuild it: run `./deploy/build-kobo.sh` again after changing code the Kobo runs. The install step warns when the ARM build comes from another commit than the setup tool.

Releases are built by GitHub Actions: pushing a tag like `v0.2.0` produces packages for macOS (Apple silicon and Intel), Windows and Linux. Each package contains the Kobo program in its `kobo/` folder.

### How it works

- `src/display/framebuffer.rs` draws into `/dev/fb0` and triggers e-ink updates through the MediaTek (`hwtcon`) or NXP (`mxcfb`) refresh ioctls, with FBInk as a fallback.
- `src/input/evdev.rs` reads the touch screen and grabs it so the paused reading app doesn't receive the taps. The reading app keeps the power button to itself, so presses are noticed through its interrupt counter, and the presses queued for the reading app are discarded on exit.
- `src/ui/` lays out and renders the cards with [tiny-skia](https://github.com/RazrFalcon/tiny-skia) and [fontdue](https://github.com/mooman219/fontdue). The same renderer produces the setup tool's preview.
- `src/setup/` is the setup tool: a local web app served on `127.0.0.1` only, since it handles your token.
- `deploy/launch.sh` is started by NickelMenu. It pauses the reading app and its watchdog, runs the dashboard, and always resumes them.

## Built with Claude

This project was built with [Claude Code](https://claude.com/claude-code), Anthropic's AI coding assistant, working together with the maintainer: from debugging the Kobo freeze and writing the e-ink and touch drivers to the setup tool, the translations and this README. Bug reports and pull requests from humans are very welcome.

## Credits

- [NickelMenu](https://pgaskin.net/NickelMenu/) by Patrick Gaskin, for the menu entry.
- [KOReader](https://github.com/koreader/koreader) and [FBInk](https://github.com/NiLuJe/FBInk), whose documented device knowledge (touch layouts, e-ink ioctls, the Nickel watchdog) made this possible.
- [gridstack.js](https://gridstackjs.com/) (MIT), for dragging and resizing cards in the setup tool's designer.
- Fonts: [Roboto](https://github.com/googlefonts/roboto) (embedded) and [Noto Sans CJK](https://github.com/notofonts/noto-cjk) (downloaded on demand, SIL Open Font License).

Not affiliated with Rakuten Kobo or Home Assistant.

## License

[MIT](LICENSE)
