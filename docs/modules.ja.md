[English](modules.md) | **日本語**

# モジュール一覧

`term_graphics` には 5 つのモジュールがある．このページでは公開項目を 1 行ずつ挙げる．
詳しい説明は rustdoc（`cargo doc --open`）にある．部品の組み合わせ方は [ガイド](guide.ja.md) を参照．

| モジュール | 役割 |
|---|---|
| [`graphics`](#graphics) | 画像の方式の判定と，1 セルの画素数 |
| [`terminal`](#terminal) | raw モードと代替画面の準備，panic に強く kitty の画像を考えた後始末 |
| [`image_cache`](#image_cache) | 作った画像の使い回しと，画像のセルに文字を書かない配置 |
| [`strokes`](#strokes) | `tiny-skia` で描く内蔵の線画フォント |
| [`version`](#version) | `v0.1.0 (abc1234)` の形の整形 |

## フィーチャ

| フィーチャ | 既定 | 効果 |
|---|---|---|
| `clap` | 無効 | `GraphicsPreference` に `clap::ValueEnum` を導出する（値は `auto`・`kitty`・`sixel`・`iterm2`・`off`．値ごとのヘルプ文は付かない）．無効なら clap に依存しない． |

## 他の crate の型

公開 API は次の crate の型を使う．アプリケーションでそれらの型を書くときは，同じメジャーバージョンを使う．

| crate | バージョン | 現れる場所 |
|---|---|---|
| `ratatui` | 0.30 | `DefaultTerminal`（`terminal::init_terminal`・`terminal::run`），`Rect`・`Size`・`Position`・`Buffer`・`Style`（`image_cache`） |
| `ratatui-image` | 11（crossterm バックエンド，既定のフィーチャは無効） | `Picker`（`GraphicsDetection::picker`・`RuntimeDetection`），`ProtocolType`（`GraphicsMode::protocol_type`），`Protocol`（`ImageCache`・`place_image`） |
| `image` | 0.25（PNG のみ） | `DynamicImage`・`RgbaImage`（`make_demo_image`・`pixmap_to_image`・`ImageCache::get_or_build_image`） |
| `tiny-skia` | 0.12 | `Pixmap`（`strokes`・`image_cache`） |

## `graphics`

判定は利用者向けの文言を持たない．`GraphicsReason` は列挙型で，文言はアプリケーションが付ける．

| 項目 | 種類 | 説明 |
|---|---|---|
| `QUERY_TIMEOUT` | 定数 | 端末への問い合わせが応答を待つ時間（2 秒）． |
| `GraphicsPreference` | 列挙型 | 利用者の指定: `Auto`（既定）・`Kitty`・`Sixel`・`Iterm2`・`Off`． |
| `GraphicsMode` | 列挙型 | 判定後に使う方式: `Kitty`・`Sixel`・`Iterm2`・`Off`（既定）． |
| `GraphicsMode::as_str` | メソッド | 小文字の名前（`kitty`・`sixel`・`iterm2`・`off`）．`Display` の出力も同じ． |
| `GraphicsMode::protocol_type` | メソッド | 対応する ratatui-image の `ProtocolType`．`Off` なら `None`． |
| `CellPixels` | 構造体 | 1 セルの画素数（`width`・`height`）．`CellPixels::new`． |
| `QueryProtocol` | 列挙型 | テストで `QueryResult` を作るための単一の方式（`Kitty`・`Iterm2`・`Sixel`・`Halfblocks`）． |
| `QueryResult` | 構造体 | 端末の応答: `kitty`・`iterm2`・`sixel` の真偽値と，省略可能な `cell_pixels`．`QueryResult::new(protocol, cell_pixels)`． |
| `GraphicsReason` | 列挙型 | 方式を選んだ理由: `Disabled`・`NotTerminal`・`MultiplexerAuto`・`Detected(mode)`・`Explicit(mode)`・`ExplicitWithWindowSize`・`NoImageProtocol`・`QueryUnavailable`・`MissingCellSize(mode)`． |
| `GraphicsDetection` | 構造体 | 判定の結果: `mode`・`cell_pixels`・`reason`．`Default` は画像なしで理由は `QueryUnavailable`． |
| `GraphicsDetection::picker` | メソッド | 方式とセルの画素数に合う ratatui-image の `Picker`．画像なしなら `None`（sixel は背景を黒にする）． |
| `DetectionInput` | 構造体 | `decide_graphics` が読むすべて: `configured`・`override_mode`・`is_terminal`・`in_tmux`・`in_screen`・`query`・`fallback_cell_pixels`． |
| `decide_graphics` | 関数 | `DetectionInput` からの純粋な判定．端末には触れない． |
| `TerminalPixelSize` | 構造体 | 端末の大きさ．セル数（`columns`・`rows`）と画素数（`width`・`height`）． |
| `update_cell_pixels` | 関数 | 大きさが変わった後にセルの画素数を計算し直す．どれかが 0 なら以前の値を保つ． |
| `TerminalEnvironment` | 構造体 | `is_terminal`・`in_tmux`（`TMUX`）・`in_screen`（`STY`）・`ssh`（`SSH_CONNECTION`/`SSH_CLIENT`/`SSH_TTY`）・`term`（`TERM`）・`term_program`（`TERM_PROGRAM`）． |
| `TerminalEnvironment::current` | 関数 | 現在のプロセスの標準入出力と環境変数を読む． |
| `RuntimeDetection` | 構造体 | `result`（`GraphicsDetection`）・`environment`・すぐ使える `picker`． |
| `detect_stdio` | 関数 | 実際の端末で判定する．raw モードを有効にした後，イベントループが入力を読む前に呼ぶ． |
| `terminal_cell_pixels` | 関数 | 端末が報告するウィンドウの大きさから求めたセルの画素数（得られれば）． |
| `make_demo_image` | 関数 | セルの大きさにぴったり合う試験画像．グラデーション，白いセルの格子，四隅の色付き画素． |

### 判定の順序

`decide_graphics` は次の規則を順に当て，最初に当てはまったもので決める．

1. 実際の指定（`override_mode`，無ければ `configured`）が `Off` → 画像なし，`Disabled`．
2. 端末でない → 画像なし，`NotTerminal`．
3. tmux か GNU screen の中で `Auto` → 画像なし，`MultiplexerAuto`．
4. `Auto`: 問い合わせの結果が無い（`detect_stdio` では，ratatui-image が代わりの picker を返さないエラーで問い合わせが失敗）→ `QueryUnavailable`．
   応答が無い場合に通常返される代わりの picker を含め，対応する方式が無い → `NoImageProtocol`．
   それ以外は kitty・iTerm2・sixel の順で最初のもの → `Detected(mode)`．問い合わせからもウィンドウの大きさからもセルの画素数が得られなければ `MissingCellSize(mode)`．
5. 方式の明示: 対応を確かめずに使う → `Explicit(mode)`（セルの画素数は問い合わせから），
   `ExplicitWithWindowSize`（ウィンドウの大きさから），どちらも無ければ画像なしで `MissingCellSize(mode)`．

### 端末ごとの対応表

状況ごとに `detect_stdio` が最終的に返すもの．«明示» は `Kitty`・`Sixel`・`Iterm2` のどれかを指定したことを指す．
問い合わせ自体は ratatui-image 11 が行う．

| 状況 | `auto` | 方式の明示 | `off` |
|---|---|---|---|
| 端末が問い合わせに応答し，kitty に対応 | kitty，`Detected(Kitty)` | 指定した方式，`Explicit(mode)` | 画像なし，`Disabled` |
| 端末が kitty も sixel も報告しないが，iTerm2 らしい（注 1） | iTerm2，`Detected(Iterm2)` | 指定した方式 | 画像なし，`Disabled` |
| 端末が応答し，sixel だけに対応 | sixel，`Detected(Sixel)` | 指定した方式 | 画像なし，`Disabled` |
| 端末が応答したが，どの画像の方式にも対応しない | 画像なし，`NoImageProtocol` | 指定した方式．セルの画素数は問い合わせかウィンドウから | 画像なし，`Disabled` |
| 端末が `QUERY_TIMEOUT` 以内に応答しない（注 2） | たいてい画像なし，`NoImageProtocol`．環境が iTerm2 を示すときは iTerm2 | ウィンドウの大きさからセルの画素数が得られれば指定した方式（`ExplicitWithWindowSize`），得られなければ画像なし，`MissingCellSize` | 画像なし，`Disabled` |
| 問い合わせがそれ以外のエラーで失敗 | 画像なし，`QueryUnavailable` | ウィンドウの大きさからセルの画素数が得られれば指定した方式，得られなければ画像なし，`MissingCellSize` | 画像なし，`Disabled` |
| tmux（`TMUX`）か GNU screen（`STY`）の中 | 画像なし，`MultiplexerAuto`（問い合わせない） | 問い合わせを行い，上と同じく指定した方式を使う（注 4） | 画像なし，`Disabled` |
| 標準入力か標準出力が端末でない | 画像なし，`NotTerminal`（問い合わせない） | 画像なし，`NotTerminal` | 画像なし，`Disabled` |
| セルの画素数が分からない（問い合わせからもウィンドウの大きさからも得られない） | 画像なし．`detect_stdio` 経由ではたいてい `NoImageProtocol`（注 2）．`decide_graphics` が大きさの無い方式を受け取ったときは `MissingCellSize(mode)` | 画像なし，`MissingCellSize(mode)` | 画像なし，`Disabled` |

注:

1. 端末は問い合わせで iTerm2 への対応を知らせない．`detect_stdio` は，ratatui-image が iTerm2 の方式を選んだときに iTerm2 に対応しているとみなす．
   ratatui-image 11.1 がそうするのは，応答が kitty も sixel も示さなかったときだけで，判断は環境変数だけによる．
   `TERM_PROGRAM` が `iTerm`・`WezTerm`・`mintty`・`vscode`・`Tabby`・`Hyper`・`rio`・`Bobcat`・`WarpTerminal` を含むか，`LC_TERMINAL` が `iTerm` を含む場合である．
2. ratatui-image 11 は，応答しない端末（や，対応する機能もフォントの大きさも返さない端末）をエラーとして返さず，代わりの picker を返す．
   フォントの大きさがどこからも得られないときは，その picker は kitty と sixel の応答も捨てる．
   これは «応答» として `decide_graphics` に届くので，理由は `QueryUnavailable` ではなく `NoImageProtocol` になる
   （環境が iTerm2 を示し，フォントの大きさをシステムから読めたときは `Detected(Iterm2)`）．
3. ratatui-image は WezTerm（`WEZTERM_EXECUTABLE`）か Konsole（`KONSOLE_VERSION`）を検出すると，kitty と sixel への対応を問い合わせない．
   そのため `auto` は，環境が iTerm2 を示せば iTerm2，そうでなければ画像なしになる．
4. tmux の中で方式を明示したときも問い合わせは行う．ratatui-image は `TERM` か `TERM_PROGRAM` に tmux を見つけると，問い合わせを tmux 用に包み，`tmux set -p allow-passthrough on` を実行する．
5. 明示した方式は端末と照らし合わせない．端末に合わない方式を選ぶと，崩れた表示になるか何も表示されない．
6. `TerminalEnvironment::ssh`・`term`・`term_program` は診断用に報告するだけで，判定には使わない．

## `terminal`

後始末の順序: 代替画面の上で kitty の画像を消す（kitty のときだけ）→ 代替画面を抜けてカーソルを表示する → raw モードを無効にする．

| 項目 | 種類 | 説明 |
|---|---|---|
| `KITTY_DELETE_ALL` | 定数 | kitty の画像をすべて消すエスケープシーケンス（`a=d,d=A`）． |
| `CleanupActions` | トレイト | 端末を戻す個々の段階（`delete_kitty_images`・`leave_screen_and_show_cursor`・`disable_raw_mode` と，panic フックと共有する状態の操作）．テストで実装すれば順序を記録できる． |
| `CrosstermCleanup` | 構造体 | crossterm を通して標準出力に行う実際の後始末．panic フックと状態を共有する． |
| `install_panic_hook` | 関数 | panic のメッセージを表示する前に端末を戻す．対象は `main` という名前のスレッドの panic だけ．2 回入れても何も起きない． |
| `TerminalGuard<C>` | 構造体 | drop か `restore()` のときに端末を戻す．戻すのは 1 回だけ． |
| `TerminalGuard::new` | 関数 | 代替画面に入る前の guard．`raw_active` は raw モードが有効かどうか． |
| `TerminalGuard::set_screen_active` | メソッド | 代替画面が有効になったことを記録する． |
| `TerminalGuard::set_graphics_mode` / `graphics_mode` | メソッド | 画像の方式を記録する / 返す．kitty なら後始末で先に画像を消す． |
| `TerminalGuard::restore` | メソッド | 途中で失敗しても全段階を実行し，最初のエラーを返す．2 回目以降は何もしない． |
| `remember_cleanup_error` | 関数 | 一連の後始末の段階のうち，最初のエラーを保つ． |
| `init_terminal` | 関数 | panic フックを入れ，raw モードを有効にし，代替画面に入り，カーソルを隠す．`(DefaultTerminal, TerminalGuard<CrosstermCleanup>)` を返す． |
| `run` | 関数 | `init_terminal`，`detect_stdio`，渡した `body`，端末の復元を順に行う．`body` のエラーが復元のエラーより優先する． |

## `image_cache`

| 項目 | 種類 | 説明 |
|---|---|---|
| `pixmap_to_image` | 関数 | tiny-skia の `Pixmap` を `image::RgbaImage` に写す（バイト列はそのまま，乗算済み）． |
| `Prepared` | 構造体 | `ImageCache::prepare` の結果: `cell_pixels` と `reset`（キャッシュを空にしたとき真）． |
| `ImageCache<K>` | 構造体 | 任意の `Hash + Eq` な `K` を鍵にした，作った protocol の集まり．最大 `limit` 件． |
| `ImageCache::new` | 関数 | 最大 `limit` 枚（最低 1 枚）を持つ空のキャッシュ． |
| `limit` / `build_count` / `len` / `is_empty` / `contains` | メソッド | 上限，これまでに作った枚数（`clear` でも戻らない），現在の件数，空かどうか，鍵の有無． |
| `clear` | メソッド | すべての画像と picker を捨てる． |
| `prepare` | メソッド | 画像なしかセルの画素数が不明なら `None`．方式かセルの画素数が変われば，項目と picker を作り直す． |
| `get_or_build` | メソッド | 鍵に対応する protocol を返す．無いときだけ `Pixmap` を描いて作る．上限に達していれば先に全件を捨てる． |
| `get_or_build_image` | メソッド | `image::DynamicImage` について同じことをする． |
| `protocol` | メソッド | `prepare` ＋ `get_or_build`．両方のクロージャにセルの画素数を渡す． |
| `place_image` | 関数 | protocol を `Buffer` の `Rect` に描き，その `Rect` を返す． |
| `ImageRegions` | 構造体 | 現在のフレームで画像が覆う矩形の集まり．`From<Rect>` と `From<Option<Rect>>` を持つ． |
| `ImageRegions::new` / `push` / `extend_option` / `clear` | メソッド | 作る，領域を記録する（空の矩形は無視），省略可能な領域を記録する，すべて忘れる． |
| `ImageRegions::areas` / `is_empty` / `covers` / `intersects` | メソッド | 領域を読む，セルや矩形が領域にかかるかを調べる． |
| `ImageRegions::set_char` | メソッド | 画像がセルを覆っておらず，バッファの内側なら文字を書く．書いたかどうかを返す． |

## `strokes`

字形は単位正方形の中の折れ線と円弧である．`(0, 0)` が左上，`(1, 1)` が右下で，y は下向き．
角度は度で，0° が右，90° が下（時計回り）．持っている字は `0`〜`9` と `A B C D E F G H I J K M N O P Q R S T U X`．

| 項目 | 種類 | 説明 |
|---|---|---|
| `GlyphStroke` | 列挙型 | 字を作る線 1 本: `Polyline(&[(x, y)])` か `Arc { center, radius, start, sweep }`． |
| `GLYPH_ASPECT` | 定数 | 標準の字の幅（高さを 1 としたとき．0.56）． |
| `GLYPH_ADVANCE` | 定数 | 字送り（高さを 1 としたとき．0.8）． |
| `GLYPH_GAP` | 定数 | 字と字の間の空き（`GLYPH_ADVANCE - GLYPH_ASPECT`）． |
| `ROUND_O_ASPECT` | 定数 | `O` と `Q` の幅（0.96）．ほぼ真円にして `0` と見分ける． |
| `glyph` | 関数 | 字の線．無ければ `None`． |
| `glyph_aspect` | 関数 | 高さに対する字の幅． |
| `TextStyle` | 構造体 | `height` と線の `width`（画素），`color`（RGB），`alpha`． |
| `text_width` | 関数 | 文字列を描いたときの幅．字形の無い字も 1 字分の幅をとる． |
| `draw_text` | 関数 | 左上から文字列を描く．字形の無い字は飛ばす． |
| `draw_text_centered` | 関数 | 点を中心に文字列を描く． |
| `draw_glyph` | 関数 | 1 字分の線を，端と角の丸い線で箱の中に描く． |

## `version`

| 項目 | 種類 | 説明 |
|---|---|---|
| `short_version_for` | 関数 | `v{version} ({git_hash})` を返す．`git_hash` が `"unknown"` なら `v{version}`．ハッシュを作る `build.rs` はアプリケーション側に置く． |
