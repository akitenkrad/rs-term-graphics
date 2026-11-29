# term-graphics

[日本語](README.ja.md)

Terminal image rendering parts shared by the [rs-games](https://github.com/akitenkrad/rs-games) terminal games
(rs-fifo-tic-tac-toe, rs-tic-tac-toe, ...). The code was moved out of rs-fifo-tic-tac-toe so every game detects
image support, restores the terminal and caches images the same way.

The crate carries no user-facing text. Detection reasons are an enum (`GraphicsReason`); each game words them
in its own languages. Colours and game-specific pictures (boards, logos, bands) stay in the games.

## Modules

| Module | Contents |
|---|---|
| `graphics` | Image protocol detection (`GraphicsPreference`, `GraphicsMode`, `decide_graphics`, `detect_stdio`): kitty / sixel / iTerm2 / off, tmux and screen, non-terminals, unanswered queries, the cell size in pixels (`update_cell_pixels` after a resize), and a test image (`make_demo_image`). |
| `terminal` | `init_terminal`, `TerminalGuard`, the panic hook and the kitty-aware teardown (delete kitty images on the alternate screen, then leave it, then leave raw mode). `terminal::run` wraps init, detection and teardown around an event loop. |
| `strokes` | A built-in stroke font (digits 0-9 and F, I, O, T, C, A, E, N, M, R, U, G, K, D, S, B, X, H, P, J, Q) drawn with `tiny-skia`. Letters a game logo needs are added here. |
| `image_cache` | `ImageCache<K>`: reuse of built image protocols keyed by any `Hash + Eq` value, reset when the mode or cell size changes. `place_image` and `ImageRegions` keep text off the cells an image covers. |
| `version` | `short_version_for(version, git_hash)` formats `v0.1.0 (abc1234)`. `build.rs` stays in each game. |

## Usage

Depend on the crate by git, pinned to a revision:

```toml
[dependencies]
term-graphics = { git = "https://github.com/akitenkrad/rs-term-graphics", rev = "<commit>", features = ["clap"] }
```

The `clap` feature derives `clap::ValueEnum` for `GraphicsPreference`, so it can be used as a `--graphics` option.
Without it the crate does not depend on clap.

```rust,no_run
use term_graphics::graphics::GraphicsPreference;

fn main() -> std::io::Result<()> {
    term_graphics::terminal::run(GraphicsPreference::Auto, None, |terminal, detected| {
        // Hand `detected.result` to the app, then run the event loop with `terminal`.
        let _ = (terminal, detected.result);
        Ok(())
    })
}
```

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test
```

`Cargo.lock` is committed so the resolved versions can be compared with the games that use this crate.

## License

MIT. See [LICENSE](LICENSE).
