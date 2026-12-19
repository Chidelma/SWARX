# Changelog

## [Unreleased]

## [26.51.06] - 2026-12-19

### Added
- Network drives in the Drives card, with their storage used and, where the system counts it, their read and write speed
- Updates in Settings: a daily check for a newer release (can be turned off), a **Check now** button, and an **Update to** button that downloads the package, checks its SHA-256 and installs it

### Changed
- Disk speeds are labelled `R:` (read) and `W:` (write) instead of arrows, in the menu bar, the taskbar strip and the Drives card

## [26.51.04] - 2026-12-17

First release.

### Added
- CPU, GPU, memory, network, disk and battery meters, refreshed every second, with a graph of the last minute
- macOS: one menu bar item per meter, a details window, Settings, launch at login, and small and medium desktop widgets
- Windows: a taskbar strip with one icon and value per meter, a details popup, Settings, and launch at login
- Linux: one tray badge per meter, a details window, Settings, and launch at login
- Drives card in the window: each external drive or other volume with its percent used and read and write speed
- Battery forecast: a graph down to empty on battery, or up to full while charging, with the clock time it will happen
- Yellow and red load colors from 75% and 90%, and an optional flash when CPU, GPU or memory use jumps
- English and French
