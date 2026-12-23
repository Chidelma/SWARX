# Contributing to Swarx

Thank you for your help. Bug reports, ideas and pull requests are welcome.

## Report a bug

Open an [issue](https://github.com/Chidelma/SWARX/issues). Say:

- which system you use (macOS, Windows or Linux) and its version
- which Swarx version you use
- what you did, what you expected and what happened

If Swarx closed by itself on Windows, attach `%LOCALAPPDATA%\Swarx\crash.log`. Read it first and remove anything private.

For a security problem, follow [SECURITY.md](SECURITY.md) instead.

## Branches

- `develop` holds finished work for the next release. Start your branch from `develop`, and open your pull request into `develop`. GitHub suggests `main`, so change the base branch.
- `main` holds released versions. A push to `main` that adds a new version to the changelog publishes a release.
- `release/<version>` branches prepare a release. The maintainer makes them.

For a large change, open an issue first, so we can agree on it before you spend time on it.

## Run the checks

The [Development](README.md#development) section of the README lists the tools to install. Run the checks for the part you changed:

| You changed | Run |
|---|---|
| Rust code, on macOS or Linux | `scripts/gates.sh` |
| Rust code, on Windows | `pwsh scripts/gates.ps1` |
| The macOS app | `SWARX_DERIVED_DATA=build/DerivedData scripts/gates-macos.sh` |
| The Windows app | `./scripts/gates-windows.ps1 -Runtime win-x64` (or `win-arm64`) |
| `CHANGELOG.md` or its script (needs Node.js) | `node --test scripts/release-changelog.test.mjs` and `node scripts/release-changelog.mjs --verify` |

You do not need all three systems. CI runs these checks on macOS, Windows and Linux for each pull request.

## Make a good pull request

- Keep it to one topic.
- Add or change tests when you change what the code does.
- Put shared logic in `crates/swarx-core` and system readers in `crates/swarx-probe`. [docs/architecture.md](docs/architecture.md) explains the layers.
- Add new text for users in both English and French. The text tables are `crates/swarx-core/locales/`, `apps/macos/Sources/SwarxKit/Localizable.xcstrings` and `apps/windows/SwarxKit/Strings*.resx`.
- If users will notice the change, add a line under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md). Do not add a version number.

By contributing, you agree that your work is under the [MIT license](LICENSE) of this project. Please also follow the [code of conduct](CODE_OF_CONDUCT.md).
