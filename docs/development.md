**English** | [日本語](development.ja.md)

# Development

## Build, test and lint

These are the commands CI runs (`.github/workflows/ci.yml`, on pushes to `main` and on pull requests):

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked
```

Run the tests both with and without features: the `clap` feature adds tests of its own, and the build
without it checks that the crate does not need clap.

Formatting uses `rustfmt.toml` in the repository (`max_width = 150`).
The crate sets `#![warn(missing_docs)]`. To check the API documentation, including the `clap` feature:

```sh
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

Tests that need a terminal are avoided: detection is tested through the pure `decide_graphics`, and teardown
order through `TerminalGuard` with a recording `CleanupActions`.

## Toolchain

- Edition: 2024.
- MSRV: not declared in `Cargo.toml` yet. The code uses `if let` chains (stable since Rust 1.88), and the
  dependency versions in the committed `Cargo.lock` require Rust 1.90 or newer. CI tests the latest stable
  toolchain only.

## Why `Cargo.lock` is committed

The lock file is committed so that the resolved dependency versions can be compared with the applications
that use this crate, and so that CI (`--locked`) builds exactly what was tested locally. It affects only
builds of this repository: applications that depend on `term-graphics` resolve their own versions within the
ranges in `Cargo.toml`.

## Adding a glyph to the stroke font

Glyphs live in `src/strokes.rs`.

1. Define the glyph as a `const` slice of `GlyphStroke` in the unit square: `(0, 0)` is the top-left corner,
   `(1, 1)` the bottom-right, y points down. Arcs take degrees: 0° points right, 90° down, and a positive
   `sweep` turns clockwise.
2. Add a match arm for the character to `glyph`.
3. If the glyph is not the standard width (`GLYPH_ASPECT`), add it to `glyph_aspect` as well.
4. Add the character to the `LETTERS` array in the tests (and update its length).
   `every_glyph_lies_inside_the_unit_square` and `logo_letters_draw_pixels_and_o_differs_from_zero` then
   cover it.
5. Add a test that the new glyph differs from the glyphs it could be mistaken for, using the
   `differing_pixels` helper as the existing tests do (for example, `O` against `0`, `Q` against `O`).
6. Update the list of characters in the module documentation of `src/strokes.rs`, and in
   [docs/guide.md](guide.md), [docs/modules.md](modules.md) and their Japanese versions.

## Releasing to crates.io

A checklist for each release:

- [ ] `Cargo.toml` metadata is ready (`description`, `keywords`, `categories`, `readme`, `rust-version`,
      `exclude`), and `rust-version` has been checked with that toolchain.
- [ ] Bump `version` in `Cargo.toml` (in 0.x, a breaking change bumps the minor version) and run
      `cargo build` so `Cargo.lock` follows.
- [ ] The repository has no changelog yet; consider adding a `CHANGELOG.md` and recording the release there.
- [ ] All CI commands above pass locally, and the CI run on GitHub for the release commit is green.
- [ ] `cargo package --list` shows only the files that should ship.
- [ ] `cargo publish --dry-run` succeeds.
- [ ] Update the install section of both READMEs if the crates.io form changes.
- [ ] Tag the release commit (for example `v0.1.0`), push the tag, then `cargo publish`.
