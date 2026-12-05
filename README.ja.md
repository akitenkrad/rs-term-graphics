<p align="center"><img src="docs/assets/hero.svg" width="100%"></p>

[English](README.md) | **日本語**

# term-graphics

`term-graphics` は，[ratatui](https://ratatui.rs) のアプリケーションで
[ratatui-image](https://github.com/ratatui/ratatui-image) を使って画像を描くための小さな部品集である．
利用者の指定・環境・端末への問い合わせの応答から，使う画像の方式（kitty・sixel・iTerm2・なし）を決める．
kitty の画像や panic のメッセージが失われないよう，端末の準備と後始末を行う．
作った画像をキャッシュし，画像が覆うセルに文字を書かないようにする．
数字やロゴの英大文字を `tiny-skia` で描くための，小さな線画フォントも持つ．
利用者向けの文言は持たず，判定の理由は列挙型で返してアプリケーションが文言を付ける．
[rs-games](https://github.com/akitenkrad/rs-games) の端末ゲームから切り出したものである．

## 導入

crates.io に公開した後は，次のように書く．

```toml
[dependencies]
term-graphics = "0.1"
# or, to use `GraphicsPreference` as a clap `ValueEnum`:
# term-graphics = { version = "0.1", features = ["clap"] }
```

それまでは，git リポジトリをリビジョンで固定して使う．

```toml
[dependencies]
term-graphics = { git = "https://github.com/akitenkrad/rs-term-graphics", rev = "<commit-sha>" }
```

公開 API は `ratatui` 0.30・`ratatui-image` 11・`image` 0.25・`tiny-skia` 0.12 の型を使う．
アプリケーションのコードでそれらの型を書くときは，同じメジャーバージョンで依存に加える．

## 使い方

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

`terminal::run` は raw モードと代替画面に入り，画像の方式を判定し，イベントループを走らせ，最後に端末を元に戻す．
ループがエラーを返した場合や panic した場合も元に戻す．

## ドキュメント

- [ガイド](docs/guide.ja.md): 画像の方式の決め方，端末の準備と後始末，大きさの変更，画像のキャッシュと配置，線画フォント，版の文字列．
- [モジュール一覧](docs/modules.ja.md): モジュールごとの公開項目，`clap` フィーチャ，端末ごとの対応表．
- [開発](docs/development.ja.md): ビルド・テスト・lint のコマンド，MSRV，字の追加，公開の手順．

API ドキュメントは `cargo doc --open` で読める．

## ライセンス

MIT．[LICENSE](LICENSE) を参照．
