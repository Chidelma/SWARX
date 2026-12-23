<p align="center">
  <img src="apps/macos/Sources/Swarx/Assets.xcassets/AppIcon.appiconset/icon_128x128@2x.png" width="88" height="88" alt="Swarx">
</p>

<h1 align="center">Swarx</h1>

<p align="center">Open-source system monitor for the macOS menu bar, the Windows taskbar and the Linux system tray.</p>

<p align="center">
  <a href="https://github.com/Chidelma/SWARX/releases"><img src="https://img.shields.io/github/v/release/Chidelma/SWARX?style=flat-square" alt="Release"></a>
  <a href="https://github.com/Chidelma/SWARX/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Chidelma/SWARX/ci.yml?branch=main&style=flat-square&label=CI" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Chidelma/SWARX?style=flat-square" alt="License"></a>
  <img src="https://img.shields.io/badge/macOS-15%2B-000000?style=flat-square" alt="macOS 15+">
  <img src="https://img.shields.io/badge/Windows-10%2F11-0078D4?style=flat-square" alt="Windows 10/11">
  <img src="https://img.shields.io/badge/Linux-GTK%204-FCC624?style=flat-square" alt="Linux (GTK 4)">
</p>

---

Swarx shows **CPU, GPU, memory, network, disk and battery** use at a glance, plus your **external drives**, refreshed every second. Click a number to open a window with one card per meter: a graph of the last minute, the details behind the number, and a forecast of when the battery will be empty or full.

One Rust core reads the system and holds the shared logic. Each system gets its own native app: **SwiftUI** on macOS, **WinUI 3** on Windows and **GTK 4** on Linux. Swarx needs no account, sends no telemetry (its only network request is a daily update check you can turn off) and uses about 3 ms of CPU time per second.

**Status:** released and in active development. The first release was on 17 December 2026. Get the newest one from [the latest release](https://github.com/Chidelma/SWARX/releases/latest), and see [CHANGELOG.md](CHANGELOG.md) for what changed. The packages are not signed yet.

## Download

Download the file for your system and processor from [Releases](https://github.com/Chidelma/SWARX/releases). Each name starts with `Swarx-v<version>-`.

| Download | Install and start | Requirements |
|---|---|---|
| `macos-universal.pkg` | Open the package and follow the installer. Swarx goes into **Applications**; open it from there | macOS 15 or later, Apple silicon or Intel |
| `win-x64.zip` or `win-arm64.zip` | Extract the whole archive and open `Swarx.exe` | Windows 10 version 2004 or later, or Windows 11. The .NET and Windows App SDK runtimes are included |
| `linux-x64.deb` or `linux-arm64.deb` | `sudo apt install ./Swarx-v<version>-linux-x64.deb`, then start **Swarx** from your app menu | Debian 13, Ubuntu 24.04 or later, with GTK 4.10+ |
| `linux-x64.tar.gz` or `linux-arm64.tar.gz` | Extract with `tar -xzf`, then run `./swarx` in the extracted folder | glibc 2.39+ and GTK 4.10+ (`libgtk-4-1`) |

Check your download against `SHA256SUMS.txt`, for example with `shasum -a 256 -c SHA256SUMS.txt --ignore-missing`.

The packages are not signed yet:

- **macOS:** if macOS says the package "can't be opened", open **System Settings → Privacy & Security** and choose **Open Anyway** next to the message about `Swarx-v<version>-macos-universal.pkg`.
- **Windows:** if SmartScreen warns on first launch, choose **More info → Run anyway**.

## What it shows

| Meter | In the bar | In the window |
|---|---|---|
| CPU | Percent in use and the cores in use (percent × logical cores) | One bar per core, user and system shares, last-minute graph |
| GPU | Percent in use and the GPU cores (Mac) or GPU memory (Windows, Linux) in use | Memory in use, highest use this session, graph. Computers that do not report GPU use say so |
| Memory | Percent used and memory in use | Used memory, memory pressure (Normal, Warning or Critical), graph |
| Network | Download and upload in MB/s | Download (blue) and upload (purple) graph, the main interface |
| Disk | Percent of the main disk used, and read and write speed | Read (blue) and write (purple) graph, free space |
| Drives | — | Every drive, in three groups: **Internal** (the startup or system drive and other drives inside the computer), **External** (USB, Thunderbolt and SD card drives) and **Network** (shared folders from other computers). Each row shows the percent used, plus `R:` read speed (blue) and `W:` write speed (purple) for drives attached to the computer. Network drives show only their storage used. A group with no drives is left out |
| Battery | — | Charge, charging state, time remaining, and a graph down to empty (on battery) or up to full (charging) with the clock time it will happen |

Percentages turn **yellow from 75%** and **red from 90%**. With **Flash on big jumps** on, a meter flashes orange when CPU, GPU or memory use jumps by a quarter or more. Swarx speaks English and French and follows the system language.

## macOS

Each meter is a menu bar item, in the form `<icon> 65% 10.4 GB`. Click any item for the window. **Settings** (in the window) chooses which meters show in the menu bar, whether they show icons, launch at login, flashing, and updates. Swarx also adds a small and a medium desktop widget with CPU, memory, disk, battery and GPU use.

## Windows

Swarx draws a strip on the taskbar, between the app buttons and the notification area: each meter has its icon on the left, its percentage on top and the amount in use below. If the taskbar has no room, Swarx narrows the gaps first, then drops meters from the right. Click the strip for the window; it closes when you click elsewhere.

The window's **Settings** button chooses which meters show on the taskbar, turns on launch at login, and checks for updates. When the strip cannot be shown, Swarx falls back to a notification-area icon, and Settings then also chooses which meter that icon shows.

If Swarx ever closes by itself, the reason is in `%LOCALAPPDATA%\Swarx\crash.log`. Please attach it to an issue.

## Linux

Swarx adds one tray badge per meter through the StatusNotifierItem protocol: KDE Plasma, Xfce, Cinnamon, and GNOME with the AppIndicator extension. Click a badge for the window. Without a tray host, Swarx shows its window, and closing it quits the app. **Settings** in the window turns on launch at login (`~/.config/autostart`) and flashing, and checks for updates. The .deb needs `curl` and `xdg-utils` for updates.

## Privacy

Swarx reads only counters that the system already keeps: processor and memory statistics, network and disk byte counts, battery state. It has no telemetry.

Swarx makes one kind of network request: it asks GitHub for the newest Swarx release, once a day and when you press **Check now** in Settings. The request goes to `api.github.com` and sends nothing about your computer. Turn off **Check for updates once a day** in Settings to stop the daily request. When you press **Update to …**, Swarx downloads the package for your system from the Swarx release on GitHub, checks its SHA-256 against the release's `SHA256SUMS.txt`, and only then opens it: the Installer on macOS, the software installer on Linux. On Windows it replaces its own files and restarts. Downloads are kept in the cache folder (`~/Library/Caches/com.chidelma.Swarx/Updates`, `%LOCALAPPDATA%\Swarx\Updates`, `~/.cache/swarx/updates`).

Swarx also writes a settings file:

| System | Settings file |
|---|---|
| macOS | `~/Library/Application Support/Swarx/settings.txt` |
| Windows | `%APPDATA%\Swarx\settings.txt` |
| Linux | `~/.config/swarx/settings.txt` |

Launch at login adds an entry to the system's own startup list. On Windows, Swarx also writes the crash log named above if it closes by itself.

## Development

Install **Rust 1.97 or later** with `clippy` and `rustfmt`, and [cargo-nextest](https://nexte.st). On Linux, also install the GTK 4 development files (`libgtk-4-dev` on Debian and Ubuntu). The Rust gates check the format, run the linter and the tests, and build the docs. They run `cargo fmt`, `cargo clippy`, `cargo nextest` and `cargo doc`:

```sh
scripts/gates.sh          # macOS and Linux
pwsh scripts/gates.ps1    # Windows
```

**macOS** needs a Mac with Apple silicon, Xcode 26 or later and [XcodeGen](https://github.com/yonaskolb/XcodeGen). The script runs `scripts/macos-bridge.sh` to build the Rust bridge and its Swift bindings, makes the project with XcodeGen, then checks the format and runs the app tests. To run the app, open the project and run the **Swarx** scheme:

```sh
SWARX_DERIVED_DATA=build/DerivedData scripts/gates-macos.sh
open apps/macos/Swarx.xcodeproj
```

**Windows** needs the .NET 10 SDK. The script builds the bridge, checks the format, runs the tests and builds the app. Use `win-x64` on x64 PCs:

```powershell
./scripts/gates-windows.ps1 -Runtime win-arm64
```

**Linux** needs only the GTK 4 files from above. This builds and starts the app:

```sh
cargo run --bin swarx
```

`scripts/package-macos.sh`, `scripts/package-windows.ps1 -Runtime <rid>` and `scripts/package-linux.sh` build the release files into `dist/`. The macOS script also needs `SWARX_DERIVED_DATA`, as above, and both Rust targets (`rustup target add aarch64-apple-darwin x86_64-apple-darwin`). See [docs/architecture.md](docs/architecture.md) for the layers.

### Releases

Releases follow the date in UTC: `YY.MM.WW.DD` is the year, the month, the week of the month and the day of the week. Weeks start on Monday, week `01` is the week that holds the 1st of the month, and Monday is day `01`. A second release on the same day adds `-1`. The macOS app, which takes only three numbers, shows the same date as `YY.MM.WWDD` (for example `26.12.401` for `26.12.04.01`). Releases before December 2026 used `YY.WW.DD` (the ISO week of the year). To release, add a section to [CHANGELOG.md](CHANGELOG.md) and merge to `main`. The release workflow builds every package, writes `SHA256SUMS.txt` and publishes the GitHub release.

## Contributing

Bug reports and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first, and follow the [code of conduct](CODE_OF_CONDUCT.md). To report a security problem, follow [SECURITY.md](SECURITY.md) and do not put the details in a public issue.

## License

[MIT](LICENSE).
