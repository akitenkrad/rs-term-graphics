<p align="center"><img src="docs/assets/hero.svg" width="100%"></p>

**English** | [日本語](README.ja.md)

# term-graphics

`term-graphics` is a small toolkit for drawing images in a [ratatui](https://ratatui.rs) application
through [ratatui-image](https://github.com/ratatui/ratatui-image). It decides which image protocol to use
(kitty, sixel, iTerm2 or none) from the user's preference, the environment and the terminal's answer to a
capability query; sets up and restores the terminal so that kitty images and panic messages are not lost;
caches built images and keeps text off the cells an image covers; and ships a small stroke font for drawing
digits and logo letters with `tiny-skia`. It carries no user-facing text: detection reasons are an enum that
the application words itself. It grew out of the [rs-games](https://github.com/akitenkrad/rs-games)
terminal games.

## Install

From crates.io:

```toml
[dependencies]
term-graphics = "0.1"
# or, to use `GraphicsPreference` as a clap `ValueEnum`:
# term-graphics = { version = "0.1", features = ["clap"] }
```

To track unreleased changes, depend on the git repository pinned to a revision:

```toml
[dependencies]
term-graphics = { git = "https://github.com/akitenkrad/rs-term-graphics", rev = "<commit-sha>" }
```

The public API uses types from `ratatui` 0.30, `ratatui-image` 11, `image` 0.25 and `tiny-skia` 0.12.
Add those crates at the same major versions when your code names their types.

## Usage

```rust,no_run
use std::io;

use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::widgets::Paragraph;
use term_graphics::graphics::GraphicsPreference;

fn main() -> io::Result<()> {
    term_graphics::terminal::run(GraphicsPreference::Auto, None, |terminal, detected| {
        let mode = detected.result.mode;
        loop {
            terminal.draw(|frame| {
                let text = format!("image mode: {mode} (press q to quit)");
                frame.render_widget(Paragraph::new(text), frame.area());
            })?;
            if let Event::Key(key) = event::read()?
                && key.code == KeyCode::Char('q')
            {
                return Ok(());
            }
        }
    })
}
```

`terminal::run` enters raw mode and the alternate screen, detects the image protocol, runs your event loop
and restores the terminal afterwards, also when the loop returns an error or panics.

## Documentation

- [Guide](docs/guide.md): deciding graphics, terminal setup and teardown, resizing, caching and placing
  images, the stroke font, version strings.
- [Module reference](docs/modules.md): public items by module, the `clap` feature, and the terminal
  support matrix.
- [Development](docs/development.md): build, test and lint commands, MSRV, adding glyphs, releasing.

The API documentation is available through `cargo doc --open`.

## License

MIT. See [LICENSE](LICENSE).
