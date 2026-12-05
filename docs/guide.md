**English** | [日本語](guide.ja.md)

# Guide

This guide walks through using `term-graphics` in a ratatui application, in the order an application meets
each part: choosing and detecting an image protocol, setting up and restoring the terminal, following
resizes, building and placing images, drawing text with the stroke font, and showing a version string.
Every item named here is listed in the [module reference](modules.md).

The examples assume these dependencies (the companion crates are only needed when your code names their
types):

```toml
[dependencies]
term-graphics = { version = "0.1", features = ["clap"] }  # or the git form from the README
ratatui = "0.30"
tiny-skia = "0.12"
clap = { version = "4", features = ["derive"] }
```

## 1. Deciding graphics

### The user's preference

`GraphicsPreference` is what the user asked for: `Auto`, `Kitty`, `Sixel`, `Iterm2` or `Off`
(`Auto` is the default). With the `clap` feature it derives `clap::ValueEnum`, so it can be a command-line
option directly. Its variants deliberately carry no doc comments, so `--help` lists only the value names.

```rust
use clap::Parser;
use term_graphics::graphics::GraphicsPreference;

#[derive(Parser)]
struct Args {
    /// Image protocol to draw with.
    #[arg(long, value_enum, default_value_t = GraphicsPreference::Auto)]
    graphics: GraphicsPreference,
}

fn main() {
    let args = Args::parse();
    println!("{:?}", args.graphics);
}
```

The detection functions take two preferences: `configured` (for example from a config file) and
`override_mode: Option<GraphicsPreference>` (for example from the command line). The override wins when it
is `Some`.

### Detecting on the real terminal: `detect_stdio`

`graphics::detect_stdio(configured, override_mode)` reads the environment, queries the terminal through
ratatui-image (waiting at most `QUERY_TIMEOUT`, 2 seconds), and returns a `RuntimeDetection`:

- `result: GraphicsDetection` — the decision: `mode: GraphicsMode`, `cell_pixels: Option<CellPixels>` and
  `reason: GraphicsReason`. Keep this in your application state.
- `environment: TerminalEnvironment` — the facts it saw (`is_terminal`, `in_tmux`, `in_screen`, `ssh`,
  `TERM`, `TERM_PROGRAM`), useful for a diagnostics screen.
- `picker: Option<ratatui_image::picker::Picker>` — a picker for the chosen protocol, or `None` when images
  are off.

The query reads the terminal's answer from standard input, so call `detect_stdio` **after raw mode is
enabled and before your event loop starts reading input**. `terminal::run` does this for you (see below).
The query is skipped when standard input/output are not terminals, when the effective preference is `Off`,
and when it is `Auto` inside tmux or GNU screen.

### The decision rules: `decide_graphics`

`decide_graphics(DetectionInput)` holds the whole decision and is pure (it never touches the terminal), so
you can unit-test your own handling of each outcome by filling `DetectionInput` by hand. The rules, first
match wins:

1. The effective preference is `Off` → off, `Disabled`.
2. Standard input or output is not a terminal → off, `NotTerminal` (even for an explicit protocol).
3. `Auto` inside tmux (`TMUX` set) or GNU screen (`STY` set) → off, `MultiplexerAuto`.
4. `Auto`:
   - no query result (`detect_stdio`: the query failed without a ratatui-image fallback picker) →
     off, `QueryUnavailable`;
   - the picker reports none of kitty / iTerm2 / sixel, including the usual fallback after no
     response → off, `NoImageProtocol`;
   - otherwise the first supported of **kitty, iTerm2, sixel**; the cell size comes from the query or else
     from the window size → `Detected(mode)`; with neither → off, `MissingCellSize(mode)`.
5. An explicit `Kitty` / `Sixel` / `Iterm2` is used without checking that the terminal supports it. The cell
   size comes from the query → `Explicit(mode)`, else from the window size → `ExplicitWithWindowSize`,
   else → off, `MissingCellSize(mode)`.

When the mode is `Off`, `cell_pixels` is `None`. How real terminals map onto these inputs (for example, a
terminal that does not answer usually arrives as an answer without image support) is in the
[terminal support matrix](modules.md#terminal-support-matrix).

```rust
use term_graphics::graphics::{
    CellPixels, DetectionInput, GraphicsMode, GraphicsPreference, GraphicsReason, QueryProtocol, QueryResult,
    decide_graphics,
};

fn main() {
    let detection = decide_graphics(DetectionInput {
        configured: GraphicsPreference::Auto,
        override_mode: None,
        is_terminal: true,
        in_tmux: false,
        in_screen: false,
        query: Some(QueryResult::new(QueryProtocol::Sixel, Some(CellPixels::new(8, 16)))),
        fallback_cell_pixels: None,
    });
    assert_eq!(detection.mode, GraphicsMode::Sixel);
    assert_eq!(detection.reason, GraphicsReason::Detected(GraphicsMode::Sixel));
    assert_eq!(detection.cell_pixels, Some(CellPixels::new(8, 16)));
}
```

### Wording the reason

The crate never produces messages. Match on `GraphicsReason` and word each case in your application's own
language and tone; the match is exhaustive, so a new variant shows up as a compile error rather than a
missing message.

```rust
use term_graphics::graphics::GraphicsReason;

fn describe(reason: GraphicsReason) -> String {
    match reason {
        GraphicsReason::Disabled => "images are turned off".into(),
        GraphicsReason::NotTerminal => "not running in a terminal".into(),
        GraphicsReason::MultiplexerAuto => "inside tmux or screen; pass --graphics to force a protocol".into(),
        GraphicsReason::Detected(mode) => format!("detected {mode}"),
        GraphicsReason::Explicit(mode) => format!("{mode} (requested)"),
        GraphicsReason::ExplicitWithWindowSize => "requested protocol; cell size taken from the window size".into(),
        GraphicsReason::NoImageProtocol => "the terminal supports no image protocol".into(),
        GraphicsReason::QueryUnavailable => "the terminal capability query failed".into(),
        GraphicsReason::MissingCellSize(mode) => format!("{mode} is available but the cell size is unknown"),
    }
}
```

`GraphicsMode` implements `Display` (`kitty`, `sixel`, `iterm2`, `off`); `as_str()` gives the same string.

## 2. Terminal setup and teardown

### The short way: `terminal::run`

`terminal::run(preference, override_mode, body)`:

1. installs the panic hook, enables raw mode, enters the alternate screen and hides the cursor
   (`init_terminal`);
2. runs `detect_stdio` and records the mode in the guard;
3. calls `body(&mut terminal, detected)` with a `ratatui::DefaultTerminal` and the `RuntimeDetection`;
4. restores the terminal, even when `body` returns an error or panics. An error from `body` takes
   precedence over a restore error.

`body` may return any value; return the detection (or a report) from it if you want to print something
after the normal screen is back. See the [README](../README.md) for a complete event loop.

### The manual way: `init_terminal` and `TerminalGuard`

Use the parts directly when you need to do something between the steps:

```rust
use std::io;

use term_graphics::graphics::{GraphicsPreference, detect_stdio};
use term_graphics::terminal::init_terminal;

fn main() -> io::Result<()> {
    // 1. Panic hook, raw mode, alternate screen, hidden cursor.
    let (mut terminal, mut guard) = init_terminal()?;
    // 2. Query the terminal after raw mode is on and before reading any input.
    let detected = detect_stdio(GraphicsPreference::Auto, None);
    // 3. Tell the guard, so kitty images are deleted before the screen is left.
    guard.set_graphics_mode(detected.result.mode);

    let outcome = run_app(&mut terminal, &detected.result);

    // 4. Restore explicitly to see the error (dropping the guard also restores).
    let restored = guard.restore();
    outcome?;
    restored?;
    // The normal screen is back: printing is safe again.
    println!("graphics: {} ({:?})", detected.result.mode, detected.result.reason);
    Ok(())
}

fn run_app(
    terminal: &mut ratatui::DefaultTerminal,
    detection: &term_graphics::graphics::GraphicsDetection,
) -> io::Result<()> {
    let _ = (terminal, detection);
    Ok(())
}
```

`TerminalGuard` restores at most once: an explicit `restore()` makes the later drop a no-op. `restore()`
runs every step even if an earlier one fails and returns the first error.

### Teardown order and the panic hook

Teardown always runs in this order:

1. delete kitty images (`KITTY_DELETE_ALL`, `ESC _Ga=d,d=A ESC \`) while still on the alternate screen —
   only when the guard's mode is `Kitty`;
2. leave the alternate screen and show the cursor;
3. disable raw mode.

The kitty images are deleted on the screen they were placed on, before that screen is left.

`install_panic_hook` (called by `init_terminal`) wraps the previous panic hook. On a panic it runs the same
steps **before** the previous hook prints the message, so the message lands on the normal screen instead of
the discarded alternate screen. It acts only for panics on the thread named `main`; a panic in a worker
thread does not tear the TUI down. Installing it more than once is a no-op. After the hook has run, the
guard only turns raw mode off, so the steps are not repeated.

For tests, `TerminalGuard<C>` is generic over `CleanupActions`; `CrosstermCleanup` is the real
implementation and a recording implementation lets you assert the order.

## 3. Handling resize

A terminal resize can change the size of a cell in pixels. Recompute it on `Event::Resize` and store it back
into your `GraphicsDetection`:

```rust
use ratatui::crossterm::event::Event;
use term_graphics::graphics::{GraphicsDetection, TerminalPixelSize, update_cell_pixels};

fn on_event(detection: &mut GraphicsDetection, event: &Event) {
    if let Event::Resize(_, _) = event
        && let Ok(size) = ratatui::crossterm::terminal::window_size()
    {
        detection.cell_pixels = update_cell_pixels(
            detection.cell_pixels,
            TerminalPixelSize {
                columns: size.columns,
                rows: size.rows,
                width: size.width,
                height: size.height,
            },
        );
    }
}
```

`update_cell_pixels(previous, size)` divides the pixel size by the cell count and keeps `previous` when any
value (or the result) is zero, so a terminal that reports no pixel size does not lose a known cell size.
`terminal_cell_pixels()` is the same computation from scratch (it returns `None` instead of a previous
value). `ImageCache` notices the new cell size on its next `prepare` and rebuilds.

## 4. Caching and placing images

`ImageCache<K>` keeps built ratatui-image protocols keyed by any `Hash + Eq` value you choose. Put
everything the picture depends on into the key, including the cell size when the picture is drawn to fit
cells.

- `ImageCache::new(limit)` holds at most `limit` images (at least 1). When a new key arrives at the limit,
  **all** entries are dropped first, then the new one is built.
- `prepare(&detection)` returns `None` when images are off or the cell size is unknown. When the mode or the
  cell size differs from the last call it drops every entry, makes a new picker from the detection, and
  reports `Prepared { reset: true, .. }` so you can clear caches of your own.
- `get_or_build(key, size, render)` builds from a `tiny_skia::Pixmap` only when `key` is not kept;
  `get_or_build_image` does the same for an `image::DynamicImage`. `size` is in cells; the image is fitted
  into it.
- `protocol(&detection, size, key, render)` is `prepare` followed by `get_or_build`, passing the cell size to
  both closures.

`place_image(frame.buffer_mut(), protocol, area)` renders the protocol into `area` and returns `area`.
Record it in an `ImageRegions` so that decorations drawn afterwards (particles, overlays) skip those cells:
`set_char` writes a character only when no image covers the position and the position is inside the buffer.

```rust
use ratatui::Frame;
use ratatui::layout::{Position, Rect, Size};
use ratatui::style::Style;
use term_graphics::graphics::{CellPixels, GraphicsDetection};
use term_graphics::image_cache::{ImageCache, ImageRegions, place_image};
use tiny_skia::{Color, Pixmap};

/// Cache key: everything the picture depends on.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct BadgeKey {
    cell: CellPixels,
    level: u8,
}

struct App {
    detection: GraphicsDetection,
    images: ImageCache<BadgeKey>,
    level: u8,
}

fn render_badge(cell: CellPixels, columns: u16, rows: u16, level: u8) -> Pixmap {
    let width = u32::from(cell.width) * u32::from(columns);
    let height = u32::from(cell.height) * u32::from(rows);
    let mut pixmap = Pixmap::new(width.max(1), height.max(1)).expect("non-zero size");
    // Paint an opaque background first (see `pixmap_to_image`).
    pixmap.fill(Color::from_rgba8(20, 24, 40, 255));
    let _ = level;
    pixmap
}

fn draw(frame: &mut Frame, app: &mut App) {
    let area = Rect::new(2, 1, 12, 4);
    let size = Size::new(area.width, area.height);
    let level = app.level;
    let mut regions = ImageRegions::new();

    let placed = app
        .images
        .protocol(
            &app.detection,
            size,
            |cell| BadgeKey { cell, level },
            |cell| render_badge(cell, size.width, size.height, level),
        )
        .map(|protocol| place_image(frame.buffer_mut(), protocol, area));

    match placed {
        Some(area) => regions.push(area),
        None => { /* images are off: draw a text fallback into `area` */ }
    }

    // Decorations drawn afterwards skip the cells the image owns.
    let buffer = frame.buffer_mut();
    for x in 0..20 {
        regions.set_char(buffer, Position::new(x, 2), '~', Style::new());
    }
}
```

`pixmap_to_image` copies the pixmap bytes as they are; tiny-skia stores premultiplied alpha, so paint an
opaque background first and the colours come out unchanged. `make_demo_image(cell, columns, rows)` builds a
test pattern (gradient, cell grid, coloured corner pixels) sized to exact cells, useful to check alignment
on a new terminal.

## 5. The stroke font

`strokes` draws text as round-capped lines with tiny-skia, so it scales to any cell size without a font
file. It has the digits `0`–`9` and the capital letters
`A B C D E F G H I J K M N O P Q R S T U X`.
Lower-case letters, punctuation, the space and the letters `L V W Y Z` are not included.

- `draw_text(pixmap, text, x, y, style)` draws from the top-left corner; `draw_text_centered` centres on a
  point.
- `TextStyle { height, width, color, alpha }`: glyph height and line width in pixels, RGB colour, opacity.
- `text_width(text, height)` is the drawn width. Characters without a glyph are skipped when drawing but
  still take one glyph width, so a space works as a gap.
- `glyph(c)` returns the strokes of a character, or `None`; `glyph_aspect(c)` its width relative to the
  height (`O` and `Q` are wider, `ROUND_O_ASPECT`, so `O` is told apart from `0`).
- `draw_glyph` draws a single `&[GlyphStroke]` into any box.

```rust
use term_graphics::strokes::{TextStyle, draw_text_centered, glyph, text_width};
use tiny_skia::{Color, Pixmap};

fn logo(width: u32, height: u32) -> Option<Pixmap> {
    let text = "SCORE 42";
    // Characters the font lacks are skipped when drawing (a space included),
    // but still take one glyph width.
    debug_assert!(text.chars().filter(|c| *c != ' ').all(|c| glyph(c).is_some()));

    let mut pixmap = Pixmap::new(width, height)?;
    pixmap.fill(Color::from_rgba8(16, 16, 24, 255));
    let glyph_height = height as f32 * 0.6;
    let style = TextStyle {
        height: glyph_height,
        width: glyph_height * 0.12,
        color: (240, 200, 80),
        alpha: 255,
    };
    assert!(text_width(text, glyph_height) <= width as f32);
    draw_text_centered(&mut pixmap, text, width as f32 / 2.0, height as f32 / 2.0, style);
    Some(pixmap)
}

fn main() {
    let pixmap = logo(320, 64).unwrap();
    println!("{}x{}", pixmap.width(), pixmap.height());
}
```

To add a glyph, see [Development](development.md#adding-a-glyph-to-the-stroke-font).

## 6. Version strings

`version::short_version_for(version, git_hash)` returns `v{version} ({git_hash})`, or `v{version}` when the
hash is `"unknown"`. A build script cannot be shared across crates, so the application embeds the hash in its
own `build.rs`:

```rust
use std::process::Command;

fn main() {
    let hash = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|hash| hash.trim().to_owned())
        .filter(|hash| !hash.is_empty())
        .unwrap_or_else(|| "unknown".to_owned());
    println!("cargo:rustc-env=GIT_HASH={hash}");
    println!("cargo:rerun-if-changed=.git/HEAD");
}
```

and formats it at run time:

```rust
use term_graphics::version::short_version_for;

fn main() {
    let version = short_version_for(env!("CARGO_PKG_VERSION"), env!("GIT_HASH"));
    println!("{version}"); // e.g. "v0.1.0 (abc1234)", or "v0.1.0" outside a git checkout
}
```

`.git/HEAD` changes when you switch branches, not on every commit; widen `rerun-if-changed` if the hash must
follow every commit in development builds. When `git` is unavailable or the build is not inside a git
checkout, the hash is `unknown` and the string is just `v{version}`.
