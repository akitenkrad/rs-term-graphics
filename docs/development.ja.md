[English](development.md) | **日本語**

# 開発

## ビルド・テスト・lint

CI（`.github/workflows/ci.yml`．`main` への push と pull request で動く）が実行するコマンドは次のとおり．

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked
```

テストはフィーチャ有りと無しの両方で走らせる．`clap` フィーチャには専用のテストがあり，フィーチャ無しのビルドで crate が clap を必要としないことを確かめる．

整形はリポジトリの `rustfmt.toml`（`max_width = 150`）に従う．
crate は `#![warn(missing_docs)]` を設定している．`clap` フィーチャを含めて API ドキュメントを確かめるには次を実行する．

```sh
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

端末を必要とするテストは置かない．判定は純粋な `decide_graphics` で，後始末の順序は記録するだけの `CleanupActions` を持たせた `TerminalGuard` で試験する．

## ツールチェイン

- エディション: 2024．
- MSRV: `Cargo.toml` にはまだ宣言していない．コードは `if let` の連鎖（Rust 1.88 で安定化）を使い，コミットしてある `Cargo.lock` の依存のバージョンは Rust 1.90 以上を要する．CI は最新の stable だけで試験する．

## `Cargo.lock` をコミットする理由

この crate を使うアプリケーションと，解決された依存のバージョンを比べられるようにするため，また CI（`--locked`）が手元で試験したものと同じものをビルドするためにコミットしている．
影響するのはこのリポジトリのビルドだけである．`term-graphics` に依存するアプリケーションは，`Cargo.toml` の範囲の中で自分のバージョンを解決する．

## 線画フォントに字を足す

字形は `src/strokes.rs` にある．

1. 字形を単位正方形の中の `GlyphStroke` の `const` スライスとして定義する．`(0, 0)` が左上，`(1, 1)` が右下で，y は下向き．
   円弧の角度は度で，0° が右，90° が下，`sweep` が正なら時計回りに進む．
2. `glyph` にその字の分岐を足す．
3. 標準の幅（`GLYPH_ASPECT`）でない字なら，`glyph_aspect` にも足す．
4. テストの `LETTERS` 配列に字を足す（配列の長さも直す）．
   これで `every_glyph_lies_inside_the_unit_square` と `logo_letters_draw_pixels_and_o_differs_from_zero` が新しい字も確かめる．
5. 取り違えそうな字と画素が十分違うことを確かめるテストを，既存のテストと同じく `differing_pixels` を使って足す（たとえば `O` と `0`，`Q` と `O`）．
6. `src/strokes.rs` のモジュールのドキュメントと，[docs/guide.ja.md](guide.ja.md)・[docs/modules.ja.md](modules.ja.md) とその英語版にある字の一覧を直す．

## crates.io への公開

公開のたびに確かめる項目:

- [ ] `Cargo.toml` のメタデータ（`description`・`keywords`・`categories`・`readme`・`rust-version`・`exclude`）が揃っている．`rust-version` はそのツールチェインで確かめてある．
- [ ] `Cargo.toml` の `version` を上げ（0.x では互換性を壊す変更でマイナーバージョンを上げる），`cargo build` を実行して `Cargo.lock` を追従させる．
- [ ] リポジトリにはまだ変更履歴が無い．`CHANGELOG.md` を作り，公開の内容をそこに記録することを検討する．
- [ ] 上の CI のコマンドが手元ですべて通り，公開するコミットの GitHub の CI も成功している．
- [ ] `cargo package --list` に，配布すべきファイルだけが並んでいる．
- [ ] `cargo publish --dry-run` が成功する．
- [ ] crates.io からの導入の書き方が変わるなら，両方の README の導入の節を直す．
- [ ] 公開するコミットにタグ（たとえば `v0.1.0`）を付けて push し，`cargo publish` を実行する．
