# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.0](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.7.2...iso10383-macros-v0.8.0) - 2026-12-29

### Added

- [**breaking**] use native-endian encoding of code bytes
- [**breaking**] enum value bytes, expose unchecked ctors

### Fixed

- [**breaking**] sort codes alphabetically on all platforms

### Other

- Add `Code::from_bytes`, impl `CoreError`.

## [0.7.2](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.7.1...iso10383-macros-v0.7.2) - 2026-12-19

### Other

- *(deps)* update itertools requirement from 0.15 to 0.16
- release v0.7.1

## [0.7.1](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.7.0...iso10383-macros-v0.7.1) - 2026-11-09

### Other

- release v0.7.1

## [0.7.0](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.6.0...iso10383-macros-v0.7.0) - 2026-10-15

### Added

- [**breaking**] add a details feature, make static data depend on it, and remove the manual code generation details
- mark expired MICs as `deprecated`

### Other

- deny warnings in docs pre-commit hook

## [0.6.0](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.5.0...iso10383-macros-v0.6.0) - 2026-10-07

### Fixed

- stable ord in minor releases
- [**breaking**] add `must_use`, remove `const`
- [**breaking**] replace `chrono` with `jiff`

### Other

- fix docs.rs badge links
- add taplo configuration

## [0.5.0](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.4.5...iso10383-macros-v0.5.0) - 2026-09-14

### Other

- *(lint)* stronger clippy
- *(ci)* fix clippy and doc build issues
- *(deps)* update quick-xml, syn
- august 2026 release and some inline decorations

## [0.4.5](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.4.3...iso10383-macros-v0.4.5) - 2026-02-17

### Other

- release v0.4.4

## [0.4.4](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.4.3...iso10383-macros-v0.4.4) - 2026-02-17

### Other

- Pin quick-xml to 0.39.0

## [0.4.3](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.4.2...iso10383-macros-v0.4.3) - 2026-02-05

### Other

- release v0.4.3

## [0.4.2](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.4.1...iso10383-macros-v0.4.2) - 2026-02-07

### Other

- release v0.4.2

## [0.4.1](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.4.0...iso10383-macros-v0.4.1) - 2026-02-05

### Added

- Add the `Code::country()` accessor.

### Other

- enhanced clippy

## [0.4.0](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.3.3...iso10383-macros-v0.4.0) - 2026-01-15

### Added

- add zerocopy features

### Other

- [**breaking**] code enum is now u32, and assigned to the ascii bytes of the MIC
- improve readmes, use for-the-badge style

## [0.3.3](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.3.2...iso10383-macros-v0.3.3) - 2026-01-11

### Other

- use flat-square badges

## [0.3.2](https://github.com/jcape/iso10383/compare/iso10383-macros-v0.3.1...iso10383-macros-v0.3.2) - 2026-01-05

### Added

- serde support and roundtrip tests
- all ALL_MICS constant

### Other

- minor fix
- update READMEs and add a ChangeLog to macros
