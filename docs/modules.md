**English** | [日本語](modules.ja.md)

# Module reference

`term_graphics` has five modules. This page lists their public items with one line each; the rustdoc
(`cargo doc --open`) has the full descriptions. For how the parts fit together, see the [guide](guide.md).

| Module | Purpose |
|---|---|
| [`graphics`](#graphics) | Image protocol detection and the cell size in pixels |
| [`terminal`](#terminal) | Raw mode and alternate screen setup with a panic-safe, kitty-aware teardown |
| [`image_cache`](#image_cache) | Reuse of built images and placement that keeps text off image cells |
| [`strokes`](#strokes) | A built-in stroke font drawn with `tiny-skia` |
| [`version`](#version) | `v0.1.0 (abc1234)` formatting |

## Feature flags

| Feature | Default | Effect |
|---|---|---|
| `clap` | off | Derives `clap::ValueEnum` for `GraphicsPreference` (values `auto`, `kitty`, `sixel`, `iterm2`, `off`, with no per-value help text). Without it the crate does not depend on clap. |

## Types from other crates

The public API uses these crates' types. Use the same major versions in your application when you name them.

| Crate | Version | Appears in |
|---|---|---|
| `ratatui` | 0.30 | `DefaultTerminal` (`terminal::init_terminal`, `terminal::run`), `Rect`, `Size`, `Position`, `Buffer`, `Style` (`image_cache`) |
| `ratatui-image` | 11 (crossterm backend, default features off) | `Picker` (`GraphicsDetection::picker`, `RuntimeDetection`), `ProtocolType` (`GraphicsMode::protocol_type`), `Protocol` (`ImageCache`, `place_image`) |
| `image` | 0.25 (PNG only) | `DynamicImage`, `RgbaImage` (`make_demo_image`, `pixmap_to_image`, `ImageCache::get_or_build_image`) |
| `tiny-skia` | 0.12 | `Pixmap` (`strokes`, `image_cache`) |

## `graphics`

Detection never carries user-facing text: `GraphicsReason` is an enum for the application to word.

| Item | Kind | Description |
|---|---|---|
| `QUERY_TIMEOUT` | const | How long the terminal query waits for an answer (2 seconds). |
| `GraphicsPreference` | enum | What the user asked for: `Auto` (default), `Kitty`, `Sixel`, `Iterm2`, `Off`. |
| `GraphicsMode` | enum | The protocol in use after detection: `Kitty`, `Sixel`, `Iterm2`, `Off` (default). |
| `GraphicsMode::as_str` | method | Lower-case name (`kitty`, `sixel`, `iterm2`, `off`); also the `Display` output. |
| `GraphicsMode::protocol_type` | method | The matching ratatui-image `ProtocolType`, or `None` for `Off`. |
| `CellPixels` | struct | Size of one cell in pixels (`width`, `height`); `CellPixels::new`. |
| `QueryProtocol` | enum | A single protocol (`Kitty`, `Iterm2`, `Sixel`, `Halfblocks`) for building a `QueryResult` in tests. |
| `QueryResult` | struct | The terminal's answer: `kitty`, `iterm2`, `sixel` flags and an optional `cell_pixels`; `QueryResult::new(protocol, cell_pixels)`. |
| `GraphicsReason` | enum | Why the mode was chosen: `Disabled`, `NotTerminal`, `MultiplexerAuto`, `Detected(mode)`, `Explicit(mode)`, `ExplicitWithWindowSize`, `NoImageProtocol`, `QueryUnavailable`, `MissingCellSize(mode)`. |
| `GraphicsDetection` | struct | The decision: `mode`, `cell_pixels`, `reason`. `Default` is off with `QueryUnavailable`. |
| `GraphicsDetection::picker` | method | A ratatui-image `Picker` for the mode and cell size, or `None` when off (sixel gets a black background). |
| `DetectionInput` | struct | Everything `decide_graphics` reads: `configured`, `override_mode`, `is_terminal`, `in_tmux`, `in_screen`, `query`, `fallback_cell_pixels`. |
| `decide_graphics` | fn | Pure decision from a `DetectionInput`; never touches the terminal. |
| `TerminalPixelSize` | struct | Terminal size in cells (`columns`, `rows`) and pixels (`width`, `height`). |
| `update_cell_pixels` | fn | Recomputes the cell size after a resize; keeps the previous value when a size is zero. |
| `TerminalEnvironment` | struct | `is_terminal`, `in_tmux` (`TMUX`), `in_screen` (`STY`), `ssh` (`SSH_CONNECTION`/`SSH_CLIENT`/`SSH_TTY`), `term` (`TERM`), `term_program` (`TERM_PROGRAM`). |
| `TerminalEnvironment::current` | fn | Reads the current process's standard streams and environment variables. |
| `RuntimeDetection` | struct | `result` (`GraphicsDetection`), `environment`, and a ready `picker`. |
| `detect_stdio` | fn | Detects on the real terminal. Call after raw mode is on and before the event loop reads input. |
| `terminal_cell_pixels` | fn | Cell size from the terminal's reported window size, if available. |
| `make_demo_image` | fn | A test image of exact cells: gradient, white cell grid, coloured corner pixels. |

### Decision order

`decide_graphics` applies these rules in order; the first that matches decides.

1. Effective preference (`override_mode`, else `configured`) is `Off` → off, `Disabled`.
2. Not a terminal → off, `NotTerminal`.
3. `Auto` inside tmux or GNU screen → off, `MultiplexerAuto`.
4. `Auto`: no query result (`detect_stdio`: query failure without a ratatui-image fallback picker) →
   `QueryUnavailable`; no supported protocol (including the usual fallback picker after no response) →
   `NoImageProtocol`; otherwise the
   first of kitty, iTerm2, sixel → `Detected(mode)`, or `MissingCellSize(mode)` when neither the query nor
   the window size gives a cell size.
5. Explicit protocol: used without a support check → `Explicit(mode)` (cell size from the query),
   `ExplicitWithWindowSize` (cell size from the window), or off with `MissingCellSize(mode)`.

### Terminal support matrix

What `detect_stdio` ends up with in each situation. "Explicit" means `Kitty`, `Sixel` or `Iterm2` was
requested. The query itself is done by ratatui-image 11.

| Situation | `auto` | Explicit protocol | `off` |
|---|---|---|---|
| Terminal answers the query and supports kitty | kitty, `Detected(Kitty)` | the requested protocol, `Explicit(mode)` | off, `Disabled` |
| Terminal reports neither kitty nor sixel but looks like iTerm2 (see note 1) | iTerm2, `Detected(Iterm2)` | the requested protocol | off, `Disabled` |
| Terminal answers and supports sixel only | sixel, `Detected(Sixel)` | the requested protocol | off, `Disabled` |
| Terminal answers but supports no image protocol | off, `NoImageProtocol` | the requested protocol, cell size from the query or the window | off, `Disabled` |
| Terminal does not answer within `QUERY_TIMEOUT` (see note 2) | usually off, `NoImageProtocol`; iTerm2 when the environment suggests it | the requested protocol if the window size gives a cell size (`ExplicitWithWindowSize`), else off, `MissingCellSize` | off, `Disabled` |
| The query fails with another error | off, `QueryUnavailable` | the requested protocol if the window size gives a cell size, else off, `MissingCellSize` | off, `Disabled` |
| Inside tmux (`TMUX`) or GNU screen (`STY`) | off, `MultiplexerAuto` (no query is sent) | the query runs and the requested protocol is used as above (see note 4) | off, `Disabled` |
| Standard input or output is not a terminal | off, `NotTerminal` (no query) | off, `NotTerminal` | off, `Disabled` |
| No cell size is known (neither the query nor the window size gives one) | off; through `detect_stdio` usually `NoImageProtocol` (see note 2), `MissingCellSize(mode)` when `decide_graphics` sees a protocol without a size | off, `MissingCellSize(mode)` | off, `Disabled` |

Notes:

1. Terminals do not announce iTerm2 support in the query. `detect_stdio` counts iTerm2 as supported when
   ratatui-image chose its iTerm2 protocol. ratatui-image 11.1 does so only when the answer named neither
   kitty nor sixel, and only from environment variables: `TERM_PROGRAM` containing `iTerm`, `WezTerm`,
   `mintty`, `vscode`, `Tabby`, `Hyper`, `rio`, `Bobcat` or `WarpTerminal`, or `LC_TERMINAL` containing
   `iTerm`.
2. ratatui-image 11 does not report a terminal that stays silent (or answers without capabilities or a font
   size) as an error; it returns a fallback picker instead. When no font size can be found at all, that
   picker also drops the kitty and sixel answers. That reaches `decide_graphics` as an answer, so
   the reason is `NoImageProtocol` (or `Detected(Iterm2)` when the environment suggests iTerm2 and the font
   size could be read from the system) rather than `QueryUnavailable`.
3. ratatui-image does not query kitty or sixel support when it detects WezTerm (`WEZTERM_EXECUTABLE`) or
   Konsole (`KONSOLE_VERSION`), so `auto` picks iTerm2 there when the environment suggests it, or off
   otherwise.
4. With an explicit protocol inside tmux, the query still runs. When ratatui-image sees tmux in `TERM` or
   `TERM_PROGRAM`, it wraps the query for tmux and runs `tmux set -p allow-passthrough on`.
5. Explicit protocols are not checked against the terminal; a wrong choice shows as garbage or nothing.
6. `TerminalEnvironment::ssh`, `term` and `term_program` are reported for diagnostics only; the decision
   does not read them.

## `terminal`

Teardown order: delete kitty images on the alternate screen (kitty mode only) → leave the alternate screen
and show the cursor → disable raw mode.

| Item | Kind | Description |
|---|---|---|
| `KITTY_DELETE_ALL` | const | The escape sequence that deletes every kitty image (`a=d,d=A`). |
| `CleanupActions` | trait | The individual restore steps (`delete_kitty_images`, `leave_screen_and_show_cursor`, `disable_raw_mode`, plus hooks shared with the panic hook); implement it in tests to record the order. |
| `CrosstermCleanup` | struct | The real cleanup on standard output through crossterm; shares its state with the panic hook. |
| `install_panic_hook` | fn | Restores the terminal before the panic message is printed. Only panics on the thread named `main`; installing twice is a no-op. |
| `TerminalGuard<C>` | struct | Restores the terminal on drop or on `restore()`, at most once. |
| `TerminalGuard::new` | fn | A guard before the alternate screen; `raw_active` says whether raw mode is on. |
| `TerminalGuard::set_screen_active` | method | Records that the alternate screen is active. |
| `TerminalGuard::set_graphics_mode` / `graphics_mode` | methods | Records / returns the image mode; kitty mode makes teardown delete images first. |
| `TerminalGuard::restore` | method | Runs every step even if one fails and returns the first error; later calls do nothing. |
| `remember_cleanup_error` | fn | Keeps the first error of a sequence of cleanup steps. |
| `init_terminal` | fn | Installs the panic hook, enables raw mode, enters the alternate screen, hides the cursor; returns `(DefaultTerminal, TerminalGuard<CrosstermCleanup>)`. |
| `run` | fn | `init_terminal`, `detect_stdio`, your `body`, then restore; an error from `body` wins over a restore error. |

## `image_cache`

| Item | Kind | Description |
|---|---|---|
| `pixmap_to_image` | fn | Copies a tiny-skia `Pixmap` into an `image::RgbaImage` (bytes unchanged, premultiplied). |
| `Prepared` | struct | Result of `ImageCache::prepare`: `cell_pixels` and `reset` (true when the cache was emptied). |
| `ImageCache<K>` | struct | Built protocols keyed by any `Hash + Eq` `K`, at most `limit` entries. |
| `ImageCache::new` | fn | An empty cache holding at most `limit` images (at least 1). |
| `limit` / `build_count` / `len` / `is_empty` / `contains` | methods | Capacity, total builds so far (not reset by `clear`), current entries, emptiness, key lookup. |
| `clear` | method | Drops every image and the picker. |
| `prepare` | method | `None` when off or the cell size is unknown; resets entries and picker when mode or cell size changed. |
| `get_or_build` | method | Returns the protocol for a key, rendering a `Pixmap` only on a miss; when full, drops all entries first. |
| `get_or_build_image` | method | Same for an `image::DynamicImage`. |
| `protocol` | method | `prepare` + `get_or_build`; both closures receive the cell size. |
| `place_image` | fn | Renders a protocol into a `Rect` of a `Buffer` and returns the `Rect`. |
| `ImageRegions` | struct | The rectangles covered by images in the current frame; `From<Rect>` and `From<Option<Rect>>`. |
| `ImageRegions::new` / `push` / `extend_option` / `clear` | methods | Create, record an area (empty areas ignored), record an optional area, forget all. |
| `ImageRegions::areas` / `is_empty` / `covers` / `intersects` | methods | Read the areas, test a cell or a rectangle against them. |
| `ImageRegions::set_char` | method | Writes a character unless an image covers the cell or it lies outside the buffer; returns whether it wrote. |

## `strokes`

Glyphs are polylines and arcs in a unit square: `(0, 0)` top-left, `(1, 1)` bottom-right, y down; angles in
degrees, 0° to the right, 90° down (clockwise). Available characters: `0`–`9` and
`A B C D E F G H I J K M N O P Q R S T U X`.

| Item | Kind | Description |
|---|---|---|
| `GlyphStroke` | enum | One line of a glyph: `Polyline(&[(x, y)])` or `Arc { center, radius, start, sweep }`. |
| `GLYPH_ASPECT` | const | Standard glyph width relative to height (0.56). |
| `GLYPH_ADVANCE` | const | Advance per glyph relative to height (0.8). |
| `GLYPH_GAP` | const | Space between glyphs (`GLYPH_ADVANCE - GLYPH_ASPECT`). |
| `ROUND_O_ASPECT` | const | Width of `O` and `Q` (0.96), nearly round so `O` differs from `0`. |
| `glyph` | fn | The strokes of a character, or `None`. |
| `glyph_aspect` | fn | Width of a character relative to height. |
| `TextStyle` | struct | `height` and line `width` in pixels, `color` (RGB), `alpha`. |
| `text_width` | fn | Drawn width of a string; characters without a glyph still take one width. |
| `draw_text` | fn | Draws a string from the top-left corner; skips characters without a glyph. |
| `draw_text_centered` | fn | Draws a string centred on a point. |
| `draw_glyph` | fn | Draws one glyph's strokes into a box with round caps and joins. |

## `version`

| Item | Kind | Description |
|---|---|---|
| `short_version_for` | fn | `v{version} ({git_hash})`, or `v{version}` when `git_hash` is `"unknown"`. The `build.rs` that produces the hash stays in the application. |
