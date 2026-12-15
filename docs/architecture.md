# Architecture

## Layers

Each layer depends only on the layers below it.

| Layer | Where | Language | Job |
|---|---|---|---|
| Probe | `crates/stats-probe` | Rust | Reads raw values from the operating system. One reader per value, with one file per platform. |
| Core | `crates/stats-core` | Rust | Sampling, history, change detection, settings and display text. No platform code. |
| Bridge | `crates/stats-ffi` | Rust (UniFFI) | Exposes the core to Swift and C#. |
| macOS app | `apps/macos` | SwiftUI, AppKit for `NSStatusItem` and `NSPopover` | Menu bar items, popups, settings, widgets. Project made by XcodeGen. |
| Windows app | `apps/windows` | C#, WinUI 3 (Windows App SDK) | Notification area icons and flyouts, settings. |
| Linux app | `crates/stats-gtk` | Rust, gtk4-rs | Tray icons (StatusNotifierItem) and popup windows, settings. |

## Platform sources

| Value | macOS | Linux | Windows |
|---|---|---|---|
| Host | `sysctl` (`hw.model`, `hw.logicalcpu`, `hw.memsize`) | DMI or device tree, `sysconf`, `sysinfo` | Registry BIOS key, `GetActiveProcessorCount`, `GlobalMemoryStatusEx` |
| CPU | `host_statistics` (`HOST_CPU_LOAD_INFO`); per core later: `host_processor_info` | `/proc/stat` | `GetSystemTimes`; per core later: `NtQuerySystemInformation` |
| Memory | `host_statistics64` (used = app + wired + compressed pages); pressure later | `/proc/meminfo` (`MemAvailable`); pressure later: `/proc/pressure/memory` | `GlobalMemoryStatusEx` (`ullAvailPhys`) |
| Disk | `statfs /`; IOKit `IOBlockStorageDriver` "Statistics" (all drivers) | `statvfs /`; `/proc/diskstats` for disks in `/sys/block` that have a `device` folder | `GetDiskFreeSpaceExW` on the Windows drive; `IOCTL_DISK_PERFORMANCE` on `PhysicalDrive0` to `15` |
| Network | `sysctl NET_RT_IFLIST2` (64-bit byte counters, loopback skipped) | `/proc/net/dev` (`lo` skipped) | `GetIfTable2` (hardware interfaces only) |
| Battery | IOKit `AppleSmartBattery` (`BatteryInstalled`, capacity, charging flags, `TimeRemaining`) | `/sys/class/power_supply/*` with `type` Battery and no `Device` scope (`capacity`, `status`) | `GetSystemPowerStatus` |
| GPU | IOKit `IOAccelerator` `PerformanceStatistics` (`Device Utilization %`, `In use system memory`) | `/sys/class/drm/card*/device/gpu_busy_percent` and `mem_info_vram_used` (AMD drivers) | PDH `\GPU Engine(*engtype_3D)\Utilization Percentage` and `\GPU Adapter Memory(*)\Dedicated Usage` |
| Bluetooth batteries | I/O Registry `BatteryPercent` | BlueZ `org.bluez.Battery1` over D-Bus | WinRT Bluetooth LE battery service |

## Slices

0. Rust workspace with the host reader on all three systems, and the gates. (Done.)
1. macOS shell: UniFFI bridge, menu bar item, popup with host information. (Done.)
2. Linux shell: GTK 4 tray item and popup with host information. (Done.)
3. Windows shell: WinUI 3 notification area icon and window with host information. (Done.)
4. CPU from end to end on all three systems: total use with user and system shares, refreshed every second. (Done. Per-core use and a history graph come with slice 11.)
5. Memory: percent used, used and available memory, refreshed every second. (Done. Memory pressure comes with slice 11.)
6. Network: download and upload speed over all interfaces, refreshed every second. (Done. The interface name and addresses come with slice 11.)
7. Disk: used percent and free space of the main disk, plus read and write speed, refreshed every second. (Done.)
8. Battery: charge percent, state and time remaining, refreshed every second; a computer without a battery shows "This computer has no battery", and the Mac shows no battery menu bar item. Linux shows no time remaining yet. (Done.)
9. GPU: use percent, memory in use and the highest use this session, refreshed every second; a computer that reports no GPU use says so (the test VMs do). Menu bar items keep a fixed name, so their order stays the same. (Done.)
10. Bluetooth device batteries.
11. Display styles, flash on large changes, item order, launch at login.
12. macOS widgets.
13. Accessibility, localization, energy checks, signing and packaging.

## Known platform limits

- GNOME shows no tray icons unless the user installs the AppIndicator extension.
- Wayland does not let an app place its own window, so the Linux window opens where the compositor puts it, not under the tray icon.
- Without a tray host the Linux app shows its window instead of an icon.
- WinUI 3 has no notification area API; the Windows app uses H.NotifyIcon, which calls `Shell_NotifyIcon` through Win32.
- Windows hides new notification area icons in the overflow panel until the user pins them.
- The C# generator (uniffi-bindgen-cs) follows UniFFI a few versions behind, so UniFFI stays pinned to the version it supports.
- macOS widgets refresh every few minutes, not every second.
- A StatusNotifierItem tray shows only an icon, so the Linux app shows the CPU percent in the icon's tooltip and in its window, not next to the icon.
- On macOS the kernel's total CPU tick counters are 32-bit. When one wraps, that one-second reading shows 0%.
