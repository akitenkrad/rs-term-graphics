# Changelog

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-14

### Breaking changes

- `ratatui-image` moves from 11 to 12. The public API exposes its `Picker`,
  `ProtocolType` and `Protocol` types, so applications must use
  `ratatui-image` 12 as well.

### Changed

- A terminal that does not answer the graphics query is no longer treated as
  iTerm2 because of environment variables such as `TERM_PROGRAM`; `auto` gives
  no images (`NoImageProtocol`) there. This follows ratatui-image 12.
- `QUERY_TIMEOUT` (2 seconds) is now a deadline for the whole query, as
  ratatui-image 12 measures it, instead of a limit on each read.

## [0.1.0] - 2026-12-06

- First release on crates.io.

[0.2.0]: https://github.com/akitenkrad/rs-term-graphics/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/akitenkrad/rs-term-graphics/releases/tag/v0.1.0
