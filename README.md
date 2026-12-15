# Stats

A macOS menu bar app that shows system activity: CPU, GPU, memory, disk, network, battery and Bluetooth device batteries.

- macOS 15 or later
- SwiftUI for the interface, Objective-C for the system readers
- Built from `project.yml` with XcodeGen

## Build and test

```sh
brew install xcodegen
STATS_DERIVED_DATA=/path/to/DerivedData scripts/gates.sh
```

## Branches

- `develop` holds finished work waiting for a release.
- Work branches start from `develop` (`feat/<name>`, `fix/<name>`).
- Releases go from `develop` through `release/<version>` into `main`.
