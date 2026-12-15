# Stats

A system monitor that lives in the menu bar (macOS), the notification area (Windows) and the system tray (Linux). It shows CPU, GPU, memory, disk, network, battery and Bluetooth device batteries.

- **Rust** reads the system values and holds the shared logic.
- **SwiftUI** draws the macOS app (macOS 15 or later).
- **WinUI 3** draws the Windows app.
- **GTK 4** draws the Linux app.

See [docs/architecture.md](docs/architecture.md) for the layers and the plan.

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

## Branches

- `develop` holds finished work waiting for a release.
- Work branches start from `develop` (`feat/<name>`, `fix/<name>`).
- Releases go from `develop` through `release/<version>` into `main`.
