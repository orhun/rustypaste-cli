# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.11.0] - 2026-12-06

### Added
- Add url_suffix option for uploaded URLs by @y2w8 in [#302](https://github.com/orhun/rustypaste-cli/pull/302)
- Support named configuration profiles by @ychampion in [#296](https://github.com/orhun/rustypaste-cli/pull/296)
- Support listing files urlencoded by @tessus in [#278](https://github.com/orhun/rustypaste-cli/pull/278)
- Support protected files by @tessus in [#270](https://github.com/orhun/rustypaste-cli/pull/270)
- Add rust-toolchain.toml; ci: remove targets by @tessus in [#267](https://github.com/orhun/rustypaste-cli/pull/267)
- Support item_type in pretty list output by @tessus in [#258](https://github.com/orhun/rustypaste-cli/pull/258)

### Changed
- Replace unmaintained multipart with multipart_ng (RUSTSEC-2023-0050) by @CarloTUM in [#295](https://github.com/orhun/rustypaste-cli/pull/295)
- Simplify handling of prettify by @tessus in [#279](https://github.com/orhun/rustypaste-cli/pull/279)
- Mask authentication tokens by @ychampion in [#265](https://github.com/orhun/rustypaste-cli/pull/265)

### Fixed
- Isolate build caches by target and update the Windows GNU build image by @ychampion in [#297](https://github.com/orhun/rustypaste-cli/pull/297)
- Migrate to ureq 3 by @ychampion in [#262](https://github.com/orhun/rustypaste-cli/pull/262)
- Prefer explicit file args over implicit non-TTY stdin by @ticpu in [#261](https://github.com/orhun/rustypaste-cli/pull/261)

### New Contributors
- @y2w8 made their first contribution in [#302](https://github.com/orhun/rustypaste-cli/pull/302)
- @ychampion made their first contribution in [#296](https://github.com/orhun/rustypaste-cli/pull/296)
- @CarloTUM made their first contribution in [#295](https://github.com/orhun/rustypaste-cli/pull/295)
- @ticpu made their first contribution in [#261](https://github.com/orhun/rustypaste-cli/pull/261)
- @mergify[bot] made their first contribution in [#259](https://github.com/orhun/rustypaste-cli/pull/259)

## [0.10.0] - 2026-07-30

### Added
- Support item_type in pretty list output
- Support upload of protected files

### Changed
- Upgrade ureq to 3.3.0
- Store authentication and deletion tokens as masked secrets
- Mergify queue: set merge_method to squash
- Bump dependencies

### Fixed
- Prefer explicit file args over implicit non-TTY stdin

## [0.9.5] - 2026-03-30

### Changed

- Replace dirs_next with etcetera by @tessus in [#243](https://github.com/orhun/rustypaste-cli/pull/243)
- Update dev gh handle by @tessus in [#190](https://github.com/orhun/rustypaste-cli/pull/190)
- Bump dependencies

[0.9.5]: https://github.com/orhun/rustypaste-cli/compare/v0.9.4...v0.9.5

## [0.9.4] - 2025-04-25

### Added

- Honor XDG_CONFIG_HOME on macOS (additionally search for the config file at the same locations as on Linux) by @tessus in [#185](https://github.com/orhun/rustypaste-cli/pull/185)

### Fixed

- No panic when creation_date_utc is null by @kanna5 in [#182](https://github.com/orhun/rustypaste-cli/pull/182)

### Changed

- Bump dependencies

## [0.9.3] - 2025-03-13

### Added

- Add option to set token from file by @nydragon in [#171](https://github.com/orhun/rustypaste-cli/pull/171)

### Changed

- Bump dependencies

## [0.9.2] - 2024-12-11

### Changed

- Bump dependencies

### Fixed

- Omit explicit lifetime by @tessus in [#156](https://github.com/orhun/rustypaste-cli/pull/156)

## [0.9.1] - 2024-08-01

### Added

- Show creation date in list output by @tessus in [#117](https://github.com/orhun/rustypaste-cli/pull/117)

See the latest rustypaste server release ([0.15.1](https://github.com/orhun/rustypaste/releases/tag/v0.15.1)) for more information.

- Add @tessus as a maintainer

### Changed

- Update license copyright years by @orhun
- Bump dependencies

## [0.9.0] - 2024-03-27

### Added

- Add argument to specify filename by @tessus in [#88](https://github.com/orhun/rustypaste-cli/pull/88)

`rustypaste` >=0.15.0 supports overriding the file name by using `filename` header. You can also use this functionality in `rpaste` as follows:

```sh
rpaste -n filename-on-server.txt awesome.txt
```

### Changed

- Simplify reading content from stdin by @tranzystorekk in [#96](https://github.com/orhun/rustypaste-cli/pull/96)
- Split workflow into stable and beta/nightly by @tessus in [#99](https://github.com/orhun/rustypaste-cli/pull/99)
- Get rid of the unmaintained actions by @tessus in [#102](https://github.com/orhun/rustypaste-cli/pull/102)
- Add Mergify config by @orhun
- Bump dependencies by @orhun

### Removed

- Remove deprecated actions by @tessus in [#101](https://github.com/orhun/rustypaste-cli/pull/101)

### New Contributors

- @tranzystorekk made their first contribution in [#96](https://github.com/orhun/rustypaste-cli/pull/96)

## [0.8.0] - 2023-09-05

### Added

- Add option to delete file(s) from server (#54)

`rustpaste` now supports deleting files starting from [`0.14.0`](https://github.com/orhun/rustypaste/releases/tag/v0.14.0) thus a new flag (`-d`) is added to `rpaste`.

```sh
rpaste -d file.txt
```

To use this feature, set tokens for both `rustypaste` and `rustypaste-cli` in the configuration file via `delete_tokens` / `delete_token` option.

### Changed

- Use IsTerminal from stdlib (#55)
- Disable Rust beta builds
- Upgrade dependencies

## [0.7.0] - 2023-08-12

### Added

- Added `-l` flag for retrieving file list from the server (#45)

For example:

```sh
rpaste -l  # JSON output
rpaste -lp # Table output (pretty)
```

`[server].expose_list` option should be set to `true` on `rustypaste` server for this flag to work.

### Removed

- Remove extra newline from version output (#36)

## [0.6.0] - 2023-07-08

### Changed

- Automatically detect if the data is piped (#28)

Now when data is piped into `rpaste`, there is no reason to add `-` as a file.

Before:

```
cat whatever.txt | rpaste -
```

After:

```
cat whatever.txt | rpaste
```

- Upgrade dependencies

## [0.5.0] - 2023-07-01

### Added

- Support using the OS TLS trust store (#18)
  - Added `use-native-certs` feature flag for enabling the default TLS implementation.

### Changed

- Mention the platform-specific configuration directory in the documentation (#10)
- Upgrade dependencies

### Fixed

- Fix the server version retrieval (#17)

## [0.4.0] - 2023-05-31

### Added

- Support uploading one shot URLs

`rustypaste` supports one shot URL uploads since [`0.10.0`](https://github.com/orhun/rustypaste/releases/tag/v0.10.0). To use this feature:

```sh
rpaste -ou https://example.com/some/long/url
```

- Add example for using the stdin
- Add installation instructions for Alpine Linux

### Changed

- Update funding options
  - [Buy me a coffee to support my open source endeavours!](https://www.buymeacoffee.com/orhun) ☕

## [0.3.0] - 2022-12-31

### Added

- Add a progress bar for upload
  - Now you can track the upload status for big files!

![demo](https://user-images.githubusercontent.com/24392180/210139218-7c309398-1e4c-4323-ace7-ba30baf3c9d2.gif)

### Updated

- Upgrade dependencies

## [0.2.0] - 2022-10-04

### Added

- Add `--server-version` flag
  - With the last release of `rustypaste`, it is now possible to retrieve the server version via `/version` endpoint.
  - You can print the server version with using `-V`/`--server-version` flag with `rustypaste-cli`.

### Updated

- Upgrade dependencies
- Enable [GitHub Sponsors](https://github.com/sponsors/orhun) for funding
  - Consider supporting me for my open-source work 💖

## [0.1.8 ... 0.1.11] - 2022-06-18

### Updated

- Build/release for more platforms (MacOS & Windows)
  - (0.1.9) Upgrade transitive dependencies
  - (0.1.9) Fix deployment workflow (remove `x86_64-pc-windows-gnu` target)
  - (0.1.10) Fix deployment workflow (use compatible commands for MacOS & Windows)
  - (0.1.11) Fix deployment workflow (set the correct artifact name for Windows assets)

## [0.1.7] - 2022-05-29

### Updated

- Upgrade dependencies

## [0.1.6] - 2022-03-31

### Updated

- Fix typo in the manpage identifier
- Use `url::Url` for parsing URLs

## [0.1.5] - 2022-03-15

### Added

- Allow specifying `prettify` in config
- Add a manpage

### Changed

- Respect `XDG_CONFIG_HOME` as global config location
- Exit with a more informative message if no address is given

## [0.1.4] - 2022-03-13

### Added

- Add instructions for installing on Arch Linux

### Updated

- Update license copyright years
- Upgrade dependencies

### Fixed

- Apply clippy::map_flatten suggestion

## [0.1.3] - 2021-11-07

### Added

- Add argument for uploading files from remote URL

## [0.1.2] - 2021-09-19

### Fixed

- Read raw bytes from stdin.
  - Fixes "stream did not contain valid UTF-8" error

## [0.1.1] - 2021-09-19

Initial release.

[0.11.0]: https://github.com/orhun/rustypaste-cli/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/orhun/rustypaste-cli/compare/v0.9.5...v0.10.0
[0.9.5]: https://github.com/orhun/rustypaste-cli/compare/v0.9.4...v0.9.5
[0.9.4]: https://github.com/orhun/rustypaste-cli/compare/v0.9.3...v0.9.4
[0.9.3]: https://github.com/orhun/rustypaste-cli/compare/v0.9.2...v0.9.3
[0.9.2]: https://github.com/orhun/rustypaste-cli/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/orhun/rustypaste-cli/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/orhun/rustypaste-cli/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/orhun/rustypaste-cli/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/orhun/rustypaste-cli/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/orhun/rustypaste-cli/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/orhun/rustypaste-cli/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/orhun/rustypaste-cli/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/orhun/rustypaste-cli/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/orhun/rustypaste-cli/compare/v0.1.11...v0.2.0
[0.1.11]: https://github.com/orhun/rustypaste-cli/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/orhun/rustypaste-cli/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/orhun/rustypaste-cli/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/orhun/rustypaste-cli/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/orhun/rustypaste-cli/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/orhun/rustypaste-cli/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/orhun/rustypaste-cli/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/orhun/rustypaste-cli/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/orhun/rustypaste-cli/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/orhun/rustypaste-cli/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/orhun/rustypaste-cli/compare/v0.1.0...v0.1.1
