[English](guide.md) | **日本語**

# ガイド

ratatui のアプリケーションで `term-graphics` を使う手順を，アプリケーションが出会う順に説明する．
画像の方式の指定と判定，端末の準備と後始末，大きさの変更への追従，画像の作成と配置，線画フォントでの文字の描画，版の文字列の表示である．
ここで挙げる項目はすべて [モジュール一覧](modules.ja.md) に載っている．

例は次の依存を前提とする（周辺の crate は，その型をコードに書くときだけ要る）．

```toml
[dependencies]
term-graphics = { version = "0.1", features = ["clap"] }  # or the git form from the README
ratatui = "0.30"
tiny-skia = "0.12"
clap = { version = "4", features = ["derive"] }
```

## 1. 画像の方式を決める

### 利用者の指定

`GraphicsPreference` は利用者の指定で，`Auto`・`Kitty`・`Sixel`・`Iterm2`・`Off` のどれかである（既定は `Auto`）．
`clap` フィーチャを有効にすると `clap::ValueEnum` を導出するので，そのままコマンドラインのオプションにできる．
各値には意図して doc コメントを付けていないので，`--help` には値の名前だけが並ぶ．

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

判定の関数は指定を 2 つ受け取る．`configured`（設定ファイルなどからの値）と，
`override_mode: Option<GraphicsPreference>`（コマンドラインなどからの値）である．`override_mode` が `Some` ならそちらが勝つ．

### 実際の端末で判定する: `detect_stdio`

`graphics::detect_stdio(configured, override_mode)` は環境を読み，ratatui-image を通して端末に問い合わせ
（最大 `QUERY_TIMEOUT`，2 秒待つ），`RuntimeDetection` を返す．

- `result: GraphicsDetection` — 判定の結果．`mode: GraphicsMode`・`cell_pixels: Option<CellPixels>`・`reason: GraphicsReason` を持つ．アプリケーションの状態に保持する．
- `environment: TerminalEnvironment` — 判定に使った事実（`is_terminal`・`in_tmux`・`in_screen`・`ssh`・`TERM`・`TERM_PROGRAM`）．診断画面に使える．
- `picker: Option<ratatui_image::picker::Picker>` — 選んだ方式の picker．画像を使わないときは `None`．

問い合わせは端末の応答を標準入力から読むので，`detect_stdio` は **raw モードを有効にした後，イベントループが入力を読み始める前** に呼ぶ．
`terminal::run` はこの順で呼ぶ（後述）．
標準入出力が端末でないとき，実際の指定が `Off` のとき，tmux や GNU screen の中で `Auto` のときは問い合わせない．

### 判定の規則: `decide_graphics`

`decide_graphics(DetectionInput)` が判定のすべてを持つ純粋な関数である（端末には触れない）．
`DetectionInput` を手で埋めれば，結果ごとのアプリケーション側の扱いを単体テストできる．
規則は次のとおりで，上から最初に当てはまったものが使われる．

1. 実際の指定が `Off` → 画像なし，`Disabled`．
2. 標準入力か標準出力が端末でない → 画像なし，`NotTerminal`（方式を明示していても）．
3. tmux（`TMUX` がある）か GNU screen（`STY` がある）の中で `Auto` → 画像なし，`MultiplexerAuto`．
4. `Auto` のとき:
   - 問い合わせの結果が無い（`detect_stdio` では，ratatui-image が代わりの picker を返さないエラーで問い合わせが失敗）→ 画像なし，`QueryUnavailable`．
   - 応答が無い場合に通常返される代わりの picker を含め，picker が kitty・iTerm2・sixel のどれも示さない → 画像なし，`NoImageProtocol`．
   - それ以外は **kitty，iTerm2，sixel** の順で最初に対応しているものを選ぶ．セルの画素数は問い合わせの値，無ければウィンドウの大きさから求めた値を使い，`Detected(mode)` となる．どちらも無ければ画像なし，`MissingCellSize(mode)`．
5. `Kitty`・`Sixel`・`Iterm2` を明示したときは，端末が対応しているかを確かめずにその方式を使う．セルの画素数が問い合わせから得られれば `Explicit(mode)`，ウィンドウの大きさから求めたなら `ExplicitWithWindowSize`，どちらも無ければ画像なし，`MissingCellSize(mode)`．

方式が `Off` のとき，`cell_pixels` は `None` である．
実際の端末がこれらの入力にどう対応するか（たとえば応答しない端末は，たいてい «画像に対応していない応答» として届く）は，[端末ごとの対応表](modules.ja.md#端末ごとの対応表) にまとめた．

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

### 理由に文言を付ける

この crate は文言を作らない．`GraphicsReason` で場合分けし，アプリケーション自身の言語と口調で文言を付ける．
`match` は網羅的なので，値が増えたときは文言の欠落ではなくコンパイルエラーとして現れる．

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

`GraphicsMode` は `Display` を実装している（`kitty`・`sixel`・`iterm2`・`off`）．`as_str()` も同じ文字列を返す．

## 2. 端末の準備と後始末

### 短い書き方: `terminal::run`

`terminal::run(preference, override_mode, body)` は次を行う．

1. panic フックを入れ，raw モードを有効にし，代替画面に入り，カーソルを隠す（`init_terminal`）．
2. `detect_stdio` を呼び，方式を guard に記録する．
3. `body(&mut terminal, detected)` を，`ratatui::DefaultTerminal` と `RuntimeDetection` を渡して呼ぶ．
4. 端末を元に戻す．`body` がエラーを返しても panic しても戻す．`body` のエラーは，元に戻すときのエラーより優先して返る．

`body` は任意の値を返せる．通常の画面に戻ってから何かを表示したいときは，判定結果（や報告）を `body` から返す．
イベントループの全体は [README](../README.ja.md) を参照．

### 手で組む書き方: `init_terminal` と `TerminalGuard`

途中の段階の間で何かをしたいときは，部品を直接使う．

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

`TerminalGuard` が端末を戻すのは 1 回だけである．`restore()` を明示的に呼べば，その後の drop は何もしない．
`restore()` は途中の段階が失敗しても残りの段階をすべて実行し，最初のエラーを返す．

### 後始末の順序と panic フック

後始末は常に次の順で行う．

1. 代替画面にいるうちに kitty の画像を消す（`KITTY_DELETE_ALL`，`ESC _Ga=d,d=A ESC \`）．guard の方式が `Kitty` のときだけ．
2. 代替画面を抜け，カーソルを表示する．
3. raw モードを無効にする．

kitty の画像は，置いた画面を抜ける前に，その画面の上で消す．

`install_panic_hook`（`init_terminal` が呼ぶ）は，それまでの panic フックを包む．
panic が起きると，それまでのフックがメッセージを表示する **前に** 同じ段階を実行する．
そのためメッセージは捨てられる代替画面ではなく，通常の画面に残る．
動くのは `main` という名前のスレッドでの panic だけで，ワーカースレッドの panic では TUI を畳まない．
2 回以上入れても何も起きない．フックが後始末をした後は，guard は raw モードを戻すだけで，同じ段階を繰り返さない．

テストのため，`TerminalGuard<C>` は `CleanupActions` について汎用になっている．
実際の実装は `CrosstermCleanup` で，記録するだけの実装を作れば順序を検証できる．

## 3. 大きさの変更への追従

端末の大きさが変わると，1 セルの画素数も変わることがある．`Event::Resize` を受けたら計算し直し，`GraphicsDetection` に書き戻す．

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

`update_cell_pixels(previous, size)` は画素の大きさをセルの数で割る．どれかの値（または結果）が 0 なら `previous` をそのまま返すので，
画素の大きさを報告しない端末でも，分かっているセルの画素数を失わない．
`terminal_cell_pixels()` は同じ計算を最初から行う（以前の値の代わりに `None` を返す）．
`ImageCache` は次の `prepare` で新しいセルの画素数に気付き，作り直す．

## 4. 画像のキャッシュと配置

`ImageCache<K>` は，作った ratatui-image の protocol を，任意の `Hash + Eq` な鍵で保持する．
絵が依存するものはすべて鍵に入れる．セルに合わせて描く絵なら，セルの画素数も入れる．

- `ImageCache::new(limit)` は最大 `limit` 枚（最低 1 枚）を保持する．上限に達した状態で新しい鍵が来ると，まず **すべて** を捨ててから新しい画像を作る．
- `prepare(&detection)` は，画像を使わないときやセルの画素数が分からないときに `None` を返す．方式かセルの画素数が前回と違えば，全項目を捨て，判定結果から picker を作り直し，`Prepared { reset: true, .. }` を返す．アプリケーション側のキャッシュもこのとき消せる．
- `get_or_build(key, size, render)` は，`key` を保持していないときだけ `tiny_skia::Pixmap` から作る．`get_or_build_image` は `image::DynamicImage` について同じことをする．`size` はセル単位で，画像はその中に収まるよう縮められる．
- `protocol(&detection, size, key, render)` は `prepare` に続けて `get_or_build` を呼び，両方のクロージャにセルの画素数を渡す．

`place_image(frame.buffer_mut(), protocol, area)` は protocol を `area` に描き，`area` を返す．
これを `ImageRegions` に記録すれば，後から描く飾り（粒子や重ね描き）がそのセルを避けられる．
`set_char` は，画像が覆っておらず，バッファの内側にある位置にだけ文字を書く．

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

`pixmap_to_image` は pixmap のバイト列をそのまま写す．tiny-skia は乗算済みアルファで持つので，先に不透明な背景を塗れば色は変わらない．
`make_demo_image(cell, columns, rows)` はセルの大きさにぴったり合う試験画像（グラデーション，セルの格子，四隅の色付き画素）を作る．新しい端末で位置合わせを確かめるのに使える．

## 5. 線画フォント

`strokes` は文字を端の丸い線として tiny-skia で描くので，フォントファイル無しにどのセルの大きさにも合わせられる．
持っている字は数字 `0`〜`9` と，英大文字 `A B C D E F G H I J K M N O P Q R S T U X` である．
英小文字，記号，空白，英大文字 `L V W Y Z` は無い．

- `draw_text(pixmap, text, x, y, style)` は左上から描く．`draw_text_centered` は点を中心に描く．
- `TextStyle { height, width, color, alpha }`: 字の高さと線の太さ（画素），RGB の色，不透明度．
- `text_width(text, height)` は描いたときの幅である．字形の無い字は描くときに飛ばすが，1 字分の幅はとるので，空白は間隔として使える．
- `glyph(c)` は字の線を返し，無ければ `None` を返す．`glyph_aspect(c)` は高さに対する字の幅である（`O` と `Q` は `ROUND_O_ASPECT` で広く，`O` と `0` を見分けられる）．
- `draw_glyph` は `&[GlyphStroke]` 1 字分を任意の箱に描く．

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

字の追加は [開発](development.ja.md#線画フォントに字を足す) を参照．

## 6. 版の文字列

`version::short_version_for(version, git_hash)` は `v{version} ({git_hash})` を返し，ハッシュが `"unknown"` なら `v{version}` を返す．
ビルドスクリプトは crate をまたいで共有できないので，ハッシュはアプリケーション自身の `build.rs` で埋め込む．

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

実行時に整形する．

```rust
use term_graphics::version::short_version_for;

fn main() {
    let version = short_version_for(env!("CARGO_PKG_VERSION"), env!("GIT_HASH"));
    println!("{version}"); // e.g. "v0.1.0 (abc1234)", or "v0.1.0" outside a git checkout
}
```

`.git/HEAD` が変わるのはブランチを切り替えたときで，コミットのたびではない．開発中のビルドでもコミットごとにハッシュを追わせたいなら，`rerun-if-changed` の対象を広げる．
`git` が無いときや，git の作業ツリーの外でビルドしたときは，ハッシュは `unknown` になり，文字列は `v{version}` だけになる．
