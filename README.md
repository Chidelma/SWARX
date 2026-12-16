# Stats

A system monitor that lives in the menu bar (macOS), the notification area (Windows) and the system tray (Linux). It shows CPU, GPU, memory, disk, network, battery and Bluetooth device batteries.

- **Rust** reads the system values and holds the shared logic.
- **SwiftUI** draws the macOS app (macOS 15 or later).
- **WinUI 3** draws the Windows app.
- **GTK 4** draws the Linux app.

See [docs/architecture.md](docs/architecture.md) for the layers and the plan.

## What it shows

- The computer's model, processor cores and memory.
- CPU use, refreshed every second: the total, and the user and system shares, and one bar per core.
- GPU use: the percent in use, GPU memory in use, and the highest use since the app started. Computers that do not report GPU use say so.
- Memory use, refreshed every second: the percent used, used memory and memory pressure (Normal, Warning or Critical).
- Network speed, refreshed every second: download and upload, over all interfaces except loopback, and the name of the main interface. The bar compares the current speed with the highest speed seen since the app started.
- Disk, refreshed every second: the percent of the main disk that is used, the free space, and the read and write speed over all physical disks.
- macOS widget: a small or medium desktop widget with CPU, memory, disk, battery and GPU use.
- Settings: launch at login; on macOS choose which meters show in the menu bar and whether they show icons; on Windows choose which meter the tray icon shows; flash an item when CPU, GPU or Memory jumps.
- History: each meter draws its last minute as a small graph.
- Devices: the battery level of connected devices that report one (for example keyboards and mice).
- Battery: the charge percent, whether it is charging, and the time remaining. Computers without a battery say so.
- Where the numbers appear:
  - macOS: one menu bar item each for CPU, GPU, memory, network and disk, plus battery on computers that have one.
  - Windows: the CPU number inside the notification area icon; all meters in its tooltip.
  - Linux: all meters in the tray icon's tooltip.
  - Every window has a section with a bar for each meter.

## Build and test the Rust layer

```sh
scripts/gates.sh            # macOS and Linux
pwsh scripts/gates.ps1      # Windows
```

The gates run `cargo fmt`, `cargo clippy`, `cargo nextest` and `cargo doc`.

## Run the Linux app

Needs the GTK 4 development files (`libgtk-4-dev` on Debian and Ubuntu).

```sh
cargo run --bin stats
```

The app adds a tray icon through the StatusNotifierItem protocol (KDE Plasma, Xfce, Cinnamon, and GNOME with the AppIndicator extension). A click on the icon shows or hides the window; its menu has "Show or Hide Details" and "Quit Stats". Without a tray host, the app shows its window, and closing it quits the app.

`ci/linux/Dockerfile` is the Linux CI image: Ubuntu 24.04 with GTK 4, Xvfb, D-Bus and Rust.

## Build and test the macOS app

Needs Xcode and XcodeGen (`brew install xcodegen`).

```sh
STATS_DERIVED_DATA=/path/to/DerivedData scripts/gates-macos.sh
```

The script builds the Rust bridge (`crates/stats-ffi`), generates the Swift bindings with UniFFI into `apps/macos/Generated`, generates `apps/macos/Stats.xcodeproj` from `apps/macos/project.yml`, checks the Swift style and runs the Swift tests.

To work in Xcode, run `scripts/macos-bridge.sh` and `xcodegen generate --spec apps/macos/project.yml` first, then open `apps/macos/Stats.xcodeproj`. Run the bridge script again after any Rust change.

The macOS app has three targets:

- `StatsBridge`: the generated UniFFI bindings and the Rust static library.
- `StatsKit`: app logic with no interface, tested by `StatsKitTests`.
- `Stats`: the menu bar app (SwiftUI and AppKit).

Builds are arm64 only for now.

## Build and test the Windows app

Needs the .NET 10 SDK and Rust with the MSVC toolchain.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\gates-windows.ps1
```

The script builds the Rust bridge (`crates/stats-ffi`) as `stats_ffi.dll`, generates the C# bindings with uniffi-bindgen-cs (`tools/uniffi-bindgen-cs`, its own Cargo workspace) into `apps/windows/StatsBridge/Generated`, checks the C# whitespace, runs the C# tests and builds the app for ARM64. Run `scripts\windows-bridge.ps1` again after any Rust change.

The Windows app has four projects in `apps/windows`:

- `StatsBridge`: the generated bindings and `stats_ffi.dll`.
- `StatsKit`: app logic with no interface, tested by `StatsKit.Tests` (MSTest).
- `Stats`: the WinUI 3 app (Windows App SDK, self-contained, not packaged). Its notification area icon comes from H.NotifyIcon.

The app shows its window at start. A click on the "S" icon in the notification area shows or hides the window; its menu has "Show or Hide Details" and "Quit Stats". Closing the window hides it. If the icon cannot be added, closing the window quits the app.

UniFFI is pinned to 0.32.2, the version uniffi-bindgen-cs v0.12.1 supports.

## Build packages

Each script writes its package to `dist/`:

- macOS: `STATS_DERIVED_DATA=<folder> scripts/package-macos.sh` makes `Stats-<version>-macos-arm64.zip`, a Release `Stats.app` with the widget, signed ad hoc.
- Linux (Debian or Ubuntu with GTK 4.10 or newer): `scripts/package-linux.sh` makes `stats_<version>_<architecture>.deb`. Install it with `sudo apt install ./dist/stats_<version>_<architecture>.deb`.
- Windows: `powershell -ExecutionPolicy Bypass -File scripts\package-windows.ps1` makes `Stats-<version>-windows-arm64.zip`, a self-contained build that needs no other install. Unzip it and run `Stats.exe`.

## Add a language

Stats ships in English and French. It follows the system language, and anything without a translation shows in English. The French text was written by Claude; a native speaker should review it.

The Rust text table is `crates/stats-core/locales/en.txt`. To add a language, copy it to `<language>.txt` (for example `de.txt`) and translate the text after each `=`. Keep the key on the left and every `{name}` value as it is. The build finds the new file by itself, and any entry you leave out shows in English.

The macOS text is in `apps/macos/Sources/StatsKit/Localizable.xcstrings`. Open it in Xcode, add the language, and fill in each entry.

The Windows text is in `apps/windows/StatsKit/Strings.resx`. Copy it to `Strings.<language>.resx` (for example `Strings.de.resx`) and translate each `<value>`.

## Branches

- `develop` holds finished work waiting for a release.
- Work branches start from `develop` (`feat/<name>`, `fix/<name>`).
- Releases go from `develop` through `release/<version>` into `main`.
