# Changelog

## [Unreleased]

## [26.12.04.01] - 2026-12-21

### Changed
- Version numbers follow `YY.MM.WW.DD` (year, month, week of the month, day of the week, in UTC) instead of `YY.WW.DD`; the macOS app shows the same date as `YY.MM.WWDD`. Apps on 26.51.06 or older do not see this release in their update check, so install it by hand once
- macOS: the package replaces the installed app whatever its version, so a move to the new version numbers installs
- The Drives card groups the drives under **Internal**, **External** and **Network**; the startup or system drive is now listed too, under Internal
- macOS: the Drives card spans the full width of the pop-up, with two drives in each row, so no card next to it stretches with empty space; without a battery, the Disk card also spans the full width, with its graph beside its values
- Windows: the Disk item in the taskbar strip shows the space used under its icon, with `R:` read above `W:` write beside it, like the Network item

### Fixed
- Windows: the bars in the Drives card no longer spring from empty every second

## [26.51.06] - 2026-12-19

### Added
- Network drives in the Drives card, with their storage used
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
