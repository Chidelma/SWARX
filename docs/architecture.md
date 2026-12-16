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
| Battery | IOKit `AppleSmartBattery` (`BatteryInstalled`, capacity, charging flags, `TimeRemaining`) | `/sys/class/power_supply/*` with `type` Battery and no `Device` scope (`capacity`, `status`, and `energy_now`/`energy_full`/`power_now` or `charge_now`/`charge_full`/`current_now` for the time left) | `GetSystemPowerStatus` |
| GPU | IOKit `IOAccelerator` `PerformanceStatistics` (`Device Utilization %`, `In use system memory`) | `/sys/class/drm/card*/device/gpu_busy_percent` and `mem_info_vram_used` (AMD drivers) | PDH `\GPU Engine(*engtype_3D)\Utilization Percentage` and `\GPU Adapter Memory(*)\Dedicated Usage` |
| Device batteries | I/O Registry `AppleDeviceManagementHIDEventService` `BatteryPercent` and `Product` | `/sys/class/power_supply/*` with `scope` Device (`capacity`, `model_name`) | SetupAPI over present devices, property `{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2` (Bluetooth battery) and `DEVPKEY_Device_FriendlyName` |

## Slices

0. Rust workspace with the host reader on all three systems, and the gates. (Done.)
1. macOS shell: UniFFI bridge, menu bar item, popup with host information. (Done.)
2. Linux shell: GTK 4 tray item and popup with host information. (Done.)
3. Windows shell: WinUI 3 notification area icon and window with host information. (Done.)
4. CPU from end to end on all three systems: total use with user and system shares, refreshed every second. (Done. Per-core use and a history graph come with slice 11.)
5. Memory: percent used, used and available memory, refreshed every second. (Done. Memory pressure comes with slice 11.)
6. Network: download and upload speed over all interfaces, refreshed every second. (Done. The interface name and addresses come with slice 11.)
7. Disk: used percent and free space of the main disk, plus read and write speed, refreshed every second. (Done.)
8. Battery: charge percent, state and time remaining, refreshed every second; a computer without a battery shows "This computer has no battery", and the Mac shows no battery menu bar item. On Linux, `SupplyLevels` works out the time left from the energy or charge left and the present power or current. (Done.)
9. GPU: use percent, memory in use and the highest use this session, refreshed every second; a computer that reports no GPU use says so (the test VMs do). Menu bar items keep a fixed name, so their order stays the same. (Done.)
10. Device batteries: a list of connected devices that report a battery, read every 30 seconds. The Windows window now scrolls and never grows past the screen. (Done.)
11. a. History graphs: each meter keeps its last 60 readings (one minute) in `FractionHistory` and draws them as a filled area under its bar. (Done.)
    b. Memory pressure and the network interface name: Memory shows Used and Pressure, Network shows Interface (the connection that moved the most data) and Download / upload. (Done.)
    b2. Per-core CPU bars: one bar per core under the CPU graph (host_processor_info on macOS, the cpuN lines of /proc/stat on Linux, NtQuerySystemInformation on Windows). (Done.)
    c. Settings: launch at login (SMAppService on macOS, the Run registry key on Windows, an autostart desktop file on Linux), which meters show in the macOS menu bar and whether they show icons, and which meter the Windows tray icon shows. Settings are a small text file read and written by stats-core. macOS keeps the menu bar order when you Command-drag an item. (Done.)
    c2. Flash on big jumps: when CPU, GPU or Memory rises by 25 points or more in one second, the macOS menu bar item turns orange, the Windows tray icon turns orange, and the Linux tray icon asks for attention. A setting turns it off. (Done.)
12. macOS widgets: the StatsWidgets extension (WidgetKit, sandboxed) shows CPU, Memory, Disk, Battery and GPU use in a small (four meters) or medium (two columns) widget. It reads the values itself through StatsKit's `SnapshotReader` and the Rust bridge, so it needs no App Group and no signing team, and asks for a new reading every 15 minutes. A meter that cannot be read in the sandbox is left out. (Done.)
13. a. Accessibility: every bar, core chart and switch has a name a screen reader can read (VoiceOver, Narrator, Orca). The per-core chart also gives each core's use as text (`PercentList`), and the history graphs are hidden from screen readers because the headline already gives the value. (Done.)
    b. Energy: the Mac refresh sleeps with a 100 ms tolerance and the Linux refresh uses a whole-second GLib timer, so the system can group wake-ups. The macOS widget asks for a reading every 15 minutes, and device batteries are read at most every 30 seconds. The Linux lane prints the app's steady CPU use per second. (Done.)
    c. Packaging: `scripts/package-macos.sh` builds a Release `Stats.app` (with the widget) and zips it, `scripts/package-linux.sh` builds a `.deb` (binary and desktop file, needs GTK 4.10 or newer), and `scripts/package-windows.ps1` publishes the Windows build for ARM64 with both .NET and the Windows App SDK inside it, checks that the .NET runtime is there, and zips it, so it starts on a PC with nothing else installed. Output goes to `dist/`. The Mac build is signed ad hoc, with the hardened runtime off, until a Developer ID certificate is added: the hardened runtime only loads frameworks from the same team, and ad hoc code has no team. The script starts the built app for 3 seconds to prove it launches. (Done.)
    d. Text tables. All text the user sees lives in one table per platform, in English for now:
       1. The Rust text (shared messages, units and the whole Linux app) is in `crates/stats-core/locales/en.txt`, one `key = text` line per entry. `TextKey` names every key, and `UiText` picks the table for the system language (through `sys-locale`), falling back to English for any missing entry. (Done.)
       2. The macOS app and widget: `apps/macos/Sources/StatsKit/Localizable.xcstrings`, a String Catalog keyed by the English text. `StatsText` looks each text up in the StatsKit bundle, and a test checks that every key is in the built table. (Done.)
       3. The Windows app: `apps/windows/StatsKit/Strings.resx`. `StatsText` reads it through a `ResourceManager`, the XAML binds to `StatsText`, and a test checks that every `StatsText` member has an entry. (Done.)
       4. French: `fr.txt`, the French entries in the catalog, `Strings.fr.resx`, and `InfoPlist.xcstrings` in the app and the widget so macOS offers French for them. Decimal numbers use the table's `number.decimal_separator`. (Done.)
    e. Signing and notarization (waits for the owner's Developer ID certificate).

## Known platform limits

- Memory pressure comes from `kern.memorystatus_vm_pressure_level` on macOS and from `/proc/pressure/memory` (some avg10: 10% or more is Warning, 30% or more is Critical) on Linux. Windows has no such value, so Stats judges it from available memory (under 20% is Warning, under 10% is Critical); Linux does the same when the pressure file is missing.

- Device batteries on macOS come only from devices that publish `BatteryPercent` (mostly Apple keyboards, mice and trackpads). Other Bluetooth LE devices, such as a Satechi mouse, would need CoreBluetooth and a Bluetooth permission prompt; Stats does not do that.
- On Linux, device batteries come from the kernel's power supply list (HID devices with `scope` Device). BlueZ battery levels over D-Bus are not read.

- GNOME shows no tray icons unless the user installs the AppIndicator extension.
- Wayland does not let an app place its own window, so the Linux window opens where the compositor puts it, not under the tray icon.
- Without a tray host the Linux app shows its window instead of an icon.
- WinUI 3 has no notification area API; the Windows app uses H.NotifyIcon, which calls `Shell_NotifyIcon` through Win32.
- Windows hides new notification area icons in the overflow panel until the user pins them.
- The C# generator (uniffi-bindgen-cs) follows UniFFI a few versions behind, so UniFFI stays pinned to the version it supports.
- macOS widgets refresh every few minutes, not every second.
- A StatusNotifierItem tray shows only an icon, so the Linux app shows the CPU percent in the icon's tooltip and in its window, not next to the icon.
- On macOS the kernel's total CPU tick counters are 32-bit. When one wraps, that one-second reading shows 0%.
