# term-graphics

[English](README.md)

[rs-games](https://github.com/akitenkrad/rs-games) の端末ゲーム（rs-fifo-tic-tac-toe・rs-tic-tac-toe など）が共有する，端末への画像描画の部品．
rs-fifo-tic-tac-toe から切り出したもので，画像に対応しているかの判定・端末の後始末・画像のキャッシュを，どのゲームも同じ作りで持つ．

この crate は利用者向けの文言を持たない．判定の理由は列挙型（`GraphicsReason`）で返し，英語・日本語の文言は各ゲームが付ける．
色とゲーム固有の絵（盤・ロゴ・帯）は各ゲームに残す．

## モジュール

| モジュール | 中身 |
|---|---|
| `graphics` | 画像の方式の判定（`GraphicsPreference`・`GraphicsMode`・`decide_graphics`・`detect_stdio`）．kitty / sixel / iTerm2 / off，tmux と screen，端末でない場合，問い合わせに応答が無い場合，1 セルの画素数（大きさが変わったときは `update_cell_pixels`），試験画像（`make_demo_image`）． |
| `terminal` | `init_terminal`・`TerminalGuard`・panic フック・kitty 画像を考えた後始末（代替画面の中で kitty 画像を消す → 代替画面を抜ける → raw モードを戻す）．`terminal::run` は初期化・判定・後始末でイベントループを包む． |
| `strokes` | `tiny-skia` で描く内蔵の線画フォント（数字 0〜9 と F・I・O・T・C・A・E・N・M・R・U・G・K・D・S・B・X・H・P・J・Q）．ゲームのロゴに要る字はここに足す． |
| `image_cache` | `ImageCache<K>`: `Hash + Eq` な任意の鍵で，作った画像の protocol を使い回す．方式か 1 セルの画素数が変わったら作り直す．`place_image` と `ImageRegions` で，画像を置いたセルに文字を書かない． |
| `version` | `short_version_for(version, git_hash)` で `v0.1.0 (abc1234)` を作る．`build.rs` は各ゲームに残す． |

## 使い方

git 依存で，rev を固定して使う．

```toml
[dependencies]
term-graphics = { git = "https://github.com/akitenkrad/rs-term-graphics", rev = "<commit>", features = ["clap"] }
```

feature `clap` を有効にすると `GraphicsPreference` に `clap::ValueEnum` が付き，`--graphics` の値として使える．
無効なら clap には依存しない．

```rust,no_run
use term_graphics::graphics::GraphicsPreference;

fn main() -> std::io::Result<()> {
    term_graphics::terminal::run(GraphicsPreference::Auto, None, |terminal, detected| {
        // `detected.result` をアプリに渡し，`terminal` でイベントループを回す．
        let _ = (terminal, detected.result);
        Ok(())
    })
}
```

## 開発

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo test
```

`Cargo.lock` はコミットする．この crate を使うゲームと，解決された版がそろっているかを見るため．

## ライセンス

MIT．[LICENSE](LICENSE) を参照．
