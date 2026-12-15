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

## Branches

- `develop` holds finished work waiting for a release.
- Work branches start from `develop` (`feat/<name>`, `fix/<name>`).
- Releases go from `develop` through `release/<version>` into `main`.
