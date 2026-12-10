# 進捗と引き継ぎ

最終更新: 2026-12-11
最終実装コミット: Step 2b-A の実装コミット（`git log --oneline -1 -- src/app/play.rs` で確認）
テスト: `cargo test` は 56 件 + doctest 2 件。clippy、fmt、`cargo doc` も warning なしで通る。

実装計画は `docs/PLAN.md`。このファイルは「今どこまで終わっていて、次に何をするか」を新しいセッションに引き継ぐためのもの。

## 現在のフェーズ

**Phase 2（TUI の骨組み）Step 2b の途中。** Phase 0（準備）、Phase 1（ドメイン）、Phase 2 Step 1（`app` の骨格、keymap、Home 画面、イベントループ）、Step 2a（`PlayState`、サンプル問題、Play 画面の描画）、cleanup（`ScreenKind`、Play テキストの `Line` 化、doc 修正）まで完了。Step 2b は `PlayState` の入力編集（2b-A）まで完了。次は `Action` / keymap / `update` の接続（2b-B+C）、その後に UI の入力欄とカーソル（2b-D）。

`PuzzleError::InvalidUrl` の追加、`PuzzleId` の UUID 化、Editor の URL 手入力は Phase 3 で実装する。決定は「Phase 1 で決めたこと」に残してある。

## Phase 0 で完成したもの

- パッケージ構成: edition 2024、`src/lib.rs` + `src/main.rs`
- lint: `Cargo.toml` の `[lints]`
  - `unsafe_code = "forbid"`
  - clippy の `all` + `pedantic`（`module_name_repetitions` と `must_use_candidate` は allow）
  - `cargo clippy --all-targets -- -D warnings` が通る
- ログ: `src/logging.rs`
  - `init()` が `WorkerGuard` を返し、`main` が保持する
  - 保存先は OS のデータディレクトリ配下 `.../situation-puzzle-tui/logs/`
  - 日次ローテーション、`RUST_LOG` でレベル変更（既定 `info`）
  - `tracing_appender::rolling::Builder` を使い、初期化失敗は panic せず `LoggingError` を返す
  - タイムスタンプとファイル名は UTC
- TUI: `src/ui.rs` と `src/lib.rs`
  - `run()` が `ratatui::try_init()` → イベントループ → `ratatui::restore()`
  - 起動画面は枠・タイトル・中央の案内文
  - `q` か `Esc` で終了（`KeyEventKind::Press` のみ反応）
  - 80×24 のスナップショットテスト（`TestBackend` + `insta`）
- 依存: `directories`、`thiserror`、`tracing`、`tracing-appender`、`tracing-subscriber`（`env-filter`）、`ratatui`、`crossterm`。dev 依存は `insta`

## Phase 1 で完成したもの（Step 1: Puzzle）

- `src/domain/mod.rs`: `pub mod puzzle;`
- `src/domain/puzzle.rs`
  - `PuzzleId`: `String` の newtype。`new` と `as_str`（doctest 付き）
  - `Language`: `English` / `Japanese` と、LLM プロンプト用の英語名を返す `as_str`
  - `Source`: `Manual` / `Generated` / `Web { url }`
  - `Puzzle`: 7つの private フィールド。`new` が trim と空文字（全角スペース含む）を検証し、アクセサは借用を返す
  - `PuzzleError`: `thiserror` で `Display` を実装
- 単体テスト11件: 空のタイトル・問題文・真相、trim、ヒントの空除去と順序、ID の等価性、アクセサ、`Language::as_str`、Web の URL、全角スペース、ヒントなし
- `Cargo.toml` に `missing_docs = "warn"` を追加し、公開アイテムの doc を整備
- `cargo test` は 12 件 + doctest 1 件。clippy と fmt も通る

## Phase 1 で完成したもの（Step 2: GameSession）

- `src/domain/mod.rs`: `pub mod game;`
- `src/domain/game.rs`
  - `Answer`: `Yes` / `No` / `Irrelevant` / `Partially`。`Copy`
  - `Turn`: 質問と回答の private フィールドとアクセサ
  - `GameStatus`: `Playing` / `Solved` / `GaveUp`
  - `GameSession`: `Puzzle` を所有し、`Vec<Turn>` と `GameStatus` を持つ。`new` / `puzzle` / `turns`（`&[Turn]`）/ `status` / `record_turn` / `give_up`
  - `record_turn(question: impl Into<String>, answer: Answer)`: `Playing` 以外なら `AlreadyFinished`、trim して空なら `EmptyQuestion`、それ以外は `Turn` を追加
  - `give_up`: `Playing` のときだけ `GaveUp` にし、それ以外は `AlreadyFinished`
  - `GameError`: `EmptyQuestion` / `AlreadyFinished` を `thiserror` で実装
- 単体テスト10件: 初期状態、質問と回答の記録、trim、順序、空文字・空白のみ・全角スペースの拒否、ギブアップ、ギブアップ後の質問拒否、2回目のギブアップ拒否、ギブアップ後も履歴が残ること
- `cargo test` は 22 件 + doctest 1 件。clippy と fmt も通る

## Phase 1 で完成したもの（Step 2b: Verdict）

- `src/domain/game.rs`
  - `Verdict`: `Correct` / `Close` / `Incorrect`。`Answer` と同じ derive
  - `GameSession::submit_verdict(verdict)`: 終了済みなら `AlreadyFinished`。`Correct` のときだけ `Solved`、`Close` / `Incorrect` は `Playing` のまま
  - `GameStatus::Solved` への遷移を追加
- 単体テスト9件: 正解で `Solved`、`Close` / `Incorrect` で `Playing` のまま、再挑戦、`Solved` 後の質問・ギブアップ・再判定の拒否、履歴の保持
- `cargo test` は 31 件 + doctest 1 件。clippy と fmt も通る

## Phase 2 で完成したもの（Step 1: app と Home）

- `src/app/mod.rs`
  - `Screen`: `Home` / `Play`。データを持たない enum（Step 2a で `Play(Box<PlayState>)` に変更）
  - `MenuItem`: `Play` / `Quit`
  - `Action`: `Quit` / `Back` / `Next` / `Previous` / `Select`
  - `State`: `screen` / `selected` / `quit` の private フィールド。`new` / `Default` / getter（`screen` / `selected` / `should_quit`）
  - `update`: 唯一の遷移場所。IO なし。`Back` は Play から Home、Home では終了。`Select` は選択中の項目を起動する
  - doc と doctest、単体テスト7件
- `src/app/keymap.rs`
  - `to_action(screen: Screen, key: KeyEvent) -> Option<Action>`
  - `KeyEventKind::Press` 以外は `None`
  - Ctrl+C は全画面で `Quit`、Esc は全画面で `Back`
  - Home のみ `q`（Back）、`j` / `↓`（Next）、`k` / `↑`（Previous）、Enter（Select）
  - Play では Esc と Ctrl+C だけ。Enter は 2c で質問送信に使うため、まだ割り当てていない
  - 単体テスト7件
- `src/ui.rs`
  - `render(frame: &mut Frame, state: &State)`。`Screen` を網羅的に `match`
  - Home: 枠、中央 20列の `List`（Play / Quit）、選択行を `reversed()`、フッター
  - Play: 仮画面（枠とフッターのみ）
  - `renders_home_screen` の 80×24 スナップショット
- `src/lib.rs`
  - `run_loop` が `State` を1つ持ち、描画 → キー入力 → keymap → update → `should_quit()` 判定
  - イベントループは `lib.rs` に置いた（`app` から `ui` への依存を作らないため）
  - 終了ログはループを抜けた後に1回
- `Cargo.toml`: 新しい依存はなし。`tokio` は Step 3 で追加する
- `cargo test` は 45 件 + doctest 2 件。clippy と fmt も通る

## Phase 2 Step 1 で決めたこと

- `update` は `State` のメソッドや trait にせず、`app::update` の自由関数にした。`State` はデータ、`update` は reducer として分ける
- `to_action` は `&State` ではなく `Screen` を受け取る。keymap は画面とキーだけで決まり、テストで State を組み立てなくて済む
- `Action` は小さな fieldless enum なので `Copy` / `Eq`。`State` は将来 `PlayState` を持つので `Copy` にしない
- `State::new` と `Default` を両方実装した（`new_without_default` 対策）
- Home の `q` は `Quit` ではなく `Back`。`Back` が Home で終了するので、終了経路を `update` に集約できる
- メニュー操作（`j` / `k` / 矢印 / Enter）は Home のみ。Play の Enter は 2c で質問送信に使う
- イベントループは `lib.rs`。PLAN のモジュール構成では `app` がループを持つが、`app` が `ui` を呼ぶ逆向き依存になるため、composition root の `lib.rs` に残す。Effect を入れるときに再検討する
- UI の `ListState` は描画ごとに作る。`app::State` には持たせない
- Home のメニューは 80列で中央に 20列。`highlight_symbol("> ")` の2列を確保するため、幅は2より広くする
- UI 文字列はまだ英語のハードコード。`i18n::Text` と `ui::theme` は Step 4 で扱う

## Phase 2 で完成したもの（Step 2a: PlayState と Play 画面）

- `src/app/play.rs`（新規）
  - `PlayState`: `GameSession` と `input: String` を持つ private フィールド。`new(puzzle)` / `session()` / `input()`
  - `sample_puzzle()`: 「The Glass of Water」をハードコード。`Puzzle::new` が失敗したら panic することを `# Panics` に明記
- `src/app/mod.rs`
  - `Screen::Play(Box<PlayState>)`。`Screen` から `Copy` / `PartialEq` を外した（`Debug` のみ）
  - `State::screen()` が `&Screen` を返す
  - `update` の `Select` で `PlayState::new(sample_puzzle())` を開始し、`Back` で `Screen::Home` に戻して `PlayState` を drop する
  - `Next` / `Previous` / `Select` は `Screen::Home` のときだけ動くようにガードした
  - doctest は `matches!(state.screen(), Screen::Play(_))`
- `src/app/keymap.rs`
  - `to_action(screen: &Screen, key: KeyEvent)`。パターンは `(&Screen::Home, ...)`（cleanup で `ScreenKind` に変更）
  - Play では Esc と Ctrl+C だけ。Enter はまだ割り当てていない
- `src/ui.rs`
  - Play: 枠、タイトル、シナリオを `Paragraph` + `Wrap { trim: true }` で表示。フッターは `Esc back · Ctrl+C quit`
  - 枠を描く `frame.render_widget(block, frame.area())` が抜けていて、スナップショットで発見して直した
- テスト: 当時 51 件 + doctest 2 件。追加は `PlayState` 2件、`update` 3件（再入場、Play 中の Quit、メニュー操作の無視）、`renders_play_screen`
- 未使用の `renders_start_screen.snap` を削除

## Phase 2 Step 2a で決めたこと

- Play のデータは `State` の別フィールドではなく `Screen::Play` に持たせた。Play なのにセッションがない状態を型で作れない
- `Screen::Play` は `Box<PlayState>`。`clippy::large_enum_variant` 対策。パターンでは `&Box<PlayState>` が deref されるので、`render_play(frame, play)` はそのまま渡せる
- `State` の `PartialEq` は外した。テストは `matches!` で書く。`State` 全体の等価性を公開 API にしない
- `screen()` は `&Screen` を返す。`Copy` でないので値では返せず、`clone()` は毎フレーム深いコピーになるため
- `update` のメニュー操作は Home 限定にした。keymap に依存せず `update` 単体で安全にするため
- keymap は `&Screen` を受け取る。`Screen` がデータを持っても、keymap は画面の種類しか見ない（cleanup で `ScreenKind` を値で受け取る形に変更）
- `sample_puzzle()` は `app::play` に置いた。Phase 3 でリポジトリから問題を取るようになったら差し替える
- Play 画面はタイトルと問題文だけ。入力欄・履歴・ギブアップは 2b / 2c

## Phase 2 Step 2a 後の cleanup で完成したもの

- `src/app/mod.rs`
  - `ScreenKind`（`Home` / `Play`）を追加。`Screen::kind()` が `&Screen` から種類だけを取り出す
  - `kind()` の `match` は網羅的に書き、画面を増やすとコンパイラが検出する
  - 単体テスト1件（`screen_kind_reports_the_screen`）
- `src/app/keymap.rs`
  - `to_action(screen: ScreenKind, key: KeyEvent)`。`&Screen` を受け取らない
  - テストから `PlayState` / `sample_puzzle` の import と `play_screen()` を削除
- `src/lib.rs`
  - `to_action(state.screen().kind(), key)` に変更
- `src/ui.rs`
  - Play のテキストを `Text::from(vec![Line::from(...), ...])` で組み立て、`format!` をやめた。借用のまま描画する
  - スナップショット `renders_play_screen.snap` は差分なし
- `src/app/play.rs`
  - `sample_puzzle()` の doc を "The sample puzzle used by the Play screen." に、`expect` を "sample puzzle fields are non-blank" に修正
- テスト: 52 件 + doctest 2 件。clippy、fmt、`cargo doc` も通る

## Phase 2 Step 2a cleanup で決めたこと

- keymap は `&Screen` ではなく `ScreenKind` を受け取る（選択肢 A）。keymap は画面の種類だけを見ればよく、テストで `PlayState` を組み立てなくて済む
- `ScreenKind` は `app` に置く。`Screen` の性質であり、keymap 専用の型ではない
- `ScreenKind` は `Copy` なので `to_action` は値で受け取る。`&ScreenKind` にしない
- `Screen::kind()` は `&Screen` から種類だけを取り出す。`Screen` と `ScreenKind` の対応は1か所（`kind()`）に閉じる
- Play のテキストは `Text` / `Line` で組み立てる。`format!` は毎フレーム `String` を確保するためやめた。`Line::from(&str)` は借用で、スナップショットは変わらない
- `sample_puzzle()` の doc は「Play 画面で使うサンプル問題」、`expect` は "sample puzzle fields are non-blank"。`# Panics` の説明はそのまま

## Phase 2 Step 2b-A で完成したもの（途中）

- `src/app/play.rs`
  - `PlayState::push_char(c: char)`: 入力行の末尾に1文字追加する
  - `PlayState::backspace()`: 入力行の末尾の1文字を消す。空のときは何もしない（`String::pop` が空でも `None` を返すだけなので、空判定の `if` は不要）
- 単体テスト4件: 文字の追加、Backspace で末尾を消す、空で Backspace しても何も起きないこと、多バイト文字（`'あ'`）の追加
- テスト: 56 件 + doctest 2 件。clippy、fmt、`cargo doc` も通る
- まだ未接続: `Action` / keymap / `update` / UI には繋いでいない。入力は画面に出ない

## Phase 2 Step 2b-A で決めたこと

- 入力の編集は `PlayState` のメソッドに閉じた。空かどうかは `update` 側で判定せず、`backspace()` が吸収する
- 消す単位は `char`（Unicode スカラー値）。結合文字や ZWJ シーケンスを1文字として扱うかは今は決めていない

## Phase 1 で決めたこと

- 判定の名前: 質問への回答4種は `Answer`（Yes / No / Irrelevant / Partially）、最終解答の判定は `Verdict`（Correct / Close / Incorrect）。PLAN.md も同じ呼び方に更新済み
- `PuzzleId` は `String` の newtype。問題 ID は UUID にする（Phase 3 で生成と検証を実装）
- `Language` はまず `English` / `Japanese` の2つ
- `Puzzle` のフィールドは id・title・scenario・solution・hints・language・source の7つ。tags と created_at は Phase 3 で足す
- `Puzzle` のフィールドは private。`Puzzle::new` が trim と空文字の検証を行い、空のタイトル・問題文・真相を持つ `Puzzle` を作れないようにする
- ヒントは `Vec<String>`。trim して空のものは捨てる
- ゲーム状態は `GameStatus`（Playing / Solved / GaveUp）
- `GameSession` は `Puzzle` を所有する（参照にしない）。`State` と `Effect` にライフタイムを伝播させないため
- 質問の記録は「回答が返ってから1回」にした（方式 A）。回答待ちの質問は Phase 2 の `State` が持ち、LLM が失敗したら捨てる
- `record_turn` の判定は「終了済み → 空質問」の順。終了後は空文字でも `AlreadyFinished`
- 質問は `impl Into<String>` で受け、trim 済みの `String` を `Turn` に保存する。`turns()` は `&[Turn]` を返す
- 問題 ID は UUID。Phase 3 で `uuid`（v4）を追加し、`PuzzleId::generate` と `PuzzleId::parse` を実装する。`PuzzleId` は `String` の newtype のまま（`as_str` とファイル名のため）。`EmptyId` は作らない
- Editor で出典 URL を手入力できるようにする。出典の表示用で、ページ取得はしない。取得は Discover（Phase 6）に任せる
- URL は `url::Url` でパースし、`http` / `https` のみ許可する。`PuzzleError::InvalidUrl` を Phase 3 で追加する。空も `InvalidUrl` に含め、`EmptyUrl` は作らない
- `PuzzleError` は今の3つ（`EmptyTitle` / `EmptyScenario` / `EmptySolution`）のまま。`InvalidUrl` は Phase 3 で追加する
- `Source::Web` は `String` のまま。`Source::Web { url: Url }` に変える案は、型で守れるが変更が大きいので見送り。Phase 3 で必要なら再検討する
- Editor では URL を取得しない。取得する場合は Discover の取得経路を使い、SSRF・タイムアウト・サイズ制限を入れる（Phase 6）
- `uuid` と `url` はまだ `Cargo.toml` に入れていない。Phase 3 で追加する

## ファイルの役割

| ファイル | 役割 |
| --- | --- |
| `src/main.rs` | ログ初期化と `run()` の呼び出し、失敗時の終了 |
| `src/lib.rs` | `run()`、イベントループ、モジュール宣言 |
| `src/app/mod.rs` | `Screen`・`ScreenKind`・`MenuItem`・`Action`・`State`・`update` と状態遷移 |
| `src/app/keymap.rs` | `ScreenKind` と `KeyEvent` から `Action` への変換とテスト |
| `src/app/play.rs` | `PlayState`・サンプル問題と Play の状態 |
| `src/ui.rs` | Home / Play の描画とスナップショットテスト |
| `src/logging.rs` | ファイルログの初期化と `LoggingError` |
| `src/domain/mod.rs` | ドメイン層のモジュール宣言 |
| `src/domain/puzzle.rs` | `PuzzleId`・`Language`・`Source`・`Puzzle`・`PuzzleError` と検証 |
| `src/domain/game.rs` | `Answer`・`Turn`・`GameStatus`・`Verdict`・`GameSession`・`GameError` とゲーム進行 |

## 決めたこと・注意点

- コード中のコメントとドキュメントコメントは英語。`docs/` と `AGENTS.md` は日本語
- UI 文字列はまだ英語のハードコード（Home と Play）。`i18n::Text` と `ui::theme` は Step 4 で扱う
- Ctrl+C は keymap で全画面 `Action::Quit` に対応済み。raw mode では SIGINT が無効なので必要
- 終了判定は `State::should_quit()`。`quit` フィールドは private のまま
- `ListState` は UI の描画ごとに作る。`app::State` には入れない
- イベントループは `lib.rs`。`app` に移すと `app → ui` の依存が生まれるので、Effect を入れるときに置き場所を再検討する
- 未使用だった `renders_start_screen.snap` は削除した。現行は `renders_home_screen.snap` と `renders_play_screen.snap`
- `Screen` は `Box<PlayState>` を持つ。`State` のサイズは小さく、パターンでは deref される
- `State` と `Screen` は `PartialEq` を持たない。画面の判定は `matches!` を使う
- `State::screen()` は `&Screen` を返す。`update` では `match &state.screen` と代入を同じ arm に書ける（NLL が効く）
- `ScreenKind` は `Screen` の種類だけを持つ `Copy` の enum。`Screen::kind()` が唯一の対応箇所
- keymap は `ScreenKind` を値で受け取る。`&Screen` を受け取るとテストで `PlayState` が必要になる
- Play のテキストは `Text` / `Line` で借用のまま組み立てる。`format!` は使わない
- `update` の `Next` / `Previous` / `Select` は Home 限定。Play では無視される（`menu_actions_are_ignored_on_play_screen`）
- Play の枠は `frame.render_widget(block, frame.area())` を忘れると消える。`INSTA_UPDATE=always` の後は `.snap` を必ず読む
- Play のフッターはまだ Enter を案内していない（2c）。`PlayState.input` もまだ UI に出ないし、キー入力にも繋がっていない。`push_char` / `backspace` は 2b-B+C で接続する
- `sample_puzzle()` は `Puzzle::new(...).expect("sample puzzle fields are non-blank")`。doc は "The sample puzzle used by the Play screen."。リテラルが空でないことを `# Panics` に書いた
- `main` のエラー表示は `Display` のみで、原因のチェーンは出ない。`color-eyre` 導入時にまとめて直す
- ログは UTC 基準。JST では日付が前日になることがある
- `cargo-insta` は未インストール。スナップショットの更新は `INSTA_UPDATE=always cargo test` で行う
- スナップショット（`.snap`）はコミットする。`*.snap.new` は `.gitignore` 済み
- `missing_docs` が有効。公開アイテムには `///`、モジュールには `//!` が必要（`/// !` と書くと別物になる）
- `cargo test` は clippy を回さない。コミット前に `cargo clippy --all-targets -- -D warnings` も実行する
- `Puzzle` の `PartialEq` は `id` を含む。中身が同じでも ID が違えば不一致になる
- clippy の suggestion がコンパイルエラーになることがある（`assert_eq!(slice, [])` は型推論に失敗）。適用前に必ずコンパイルで確かめる
- `GameStatus::Solved` は `submit_verdict(Verdict::Correct)` でのみ遷移する。`Close` / `Incorrect` は `Playing` のまま
- `submit_verdict` は `Close` / `Incorrect` でも `Ok(())` を返す。呼び出し側は `status()` で結果を読む
- `PuzzleId` はまだ空文字を許す。UUID 化と `PuzzleId::parse` は Phase 3
- `Source::Web` の URL はまだ検証していない。Editor の URL 手入力と `PuzzleError::InvalidUrl` は Phase 3
- `uuid` と `url` はまだ直接依存にない。Phase 3 で `Cargo.toml` に追加する
- `record_turn` は `question.into()` で `String` を所有してから `trim()` する。`trim()` は元の `String` を借りる `&str` を返すので、`trimmed` を使う間は元の `String` を drop できない
- `domain` は ratatui・tokio・reqwest に依存していない（`src/domain` を検索して確認済み）

## 確認コマンド

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo doc --no-deps
cargo run
```

`cargo doc` は warning が出ないことも確認する。`cargo run` は Home で `q` / Esc、どの画面でも Ctrl+C で終了する。Home では `j` / `k` / 矢印で選択、Enter で決定する。Play はタイトルと問題文を表示し、Esc で Home に戻る。入力欄は 2b で追加する（今はまだキー入力に繋がっていない）。

## 次にやること（Phase 2 Step 2b）

2b-A（`PlayState` の入力編集）は完了。残りは次のとおり。

1. ~~`PlayState` に `push_char(char)` と `backspace()` を足す~~ → 完了（2b-A）
2. 2b-B+C（1コミットでまとめる）: `Action` に `Input(char)` と `Backspace` を足し、keymap と `update` を同じコミットで繋ぐ。`Action` を足すと `update` の `match` が非網羅になりコンパイルが通らなくなるため、分けて緑を保てない
   - keymap: `ScreenKind::Play` では Ctrl / Alt なしの文字を `Input`、Backspace を `Backspace` にする。`q` は Play では `Input('q')` になる。Esc / Ctrl+C は今のまま
   - keymap の doc と既存テスト3件（Play の `q` / `j` / `k` は `None` ではなく `Input(...)`）を直す
   - `update`: `Screen::Play(play)` のときだけ入力を編集する。Home では無視
   - テスト: keymap の通常文字・SHIFT 付き大文字・Backspace・Ctrl/Alt 付き文字、`update` の Play で追加と削除、Home で無視
3. 2b-D: `ui`: 入力行とカーソルを描く。カーソル位置の幅は `unicode-width` で計算する（`len()` や `chars().count()` を使わない）。`Cargo.toml` への `unicode-width` 追加はオーナーが行う（Cargo.lock には 0.2.3 が既にある）
   - 入力行のスナップショット（`renders_play_screen` の更新と、日本語 + カーソル位置のテスト）

完了の目安: Play で文字が打てて Backspace で消せて、Esc で Home に戻れる。

Enter での質問送信、ダミー回答、履歴、ギブアップは 2c。`Effect` と `tokio` は Step 3。ヒントと最終解答の判定は Phase 5。

## 残っている小さな改善（任意）

- 日本語の問題文を含む Play のスナップショット。2b で入力欄とカーソルが入るので、同じテストで「日本語 + カーソル位置」を撮るのが効率的（Phase 2 の終わりでも可）

## 未決事項

Phase 1 の未決事項はすべて解消した。

- `PuzzleError`: 今は3つ。`InvalidUrl` は Phase 3
- `Verdict` の API: `submit_verdict` で決定・実装済み
- 問題 ID: UUID（Phase 3 で実装）
- 手入力 URL: 出典表示用に許可。取得はしない（Phase 3）
- `GameSession` の所有: `Puzzle` を所有する（呼び出し側が clone して渡す）

Phase 2 Step 1、Step 2a、2a 後の cleanup の未決事項は解消した。2b 以降で決めることは `docs/PLAN.md` の「未決事項」と、実装中に相談する。主なものは次のとおり。

- Play の文字入力・Backspace を `Action` にどう載せるか（2b）→ `Action::Input(char)` / `Action::Backspace` の方針で 2b-B+C に進む。貼り付け用の `Input(String)` は今は作らない
- ダミー回答を同期で返すか、Step 3 で `tokio` を入れるか
- `i18n::Text` と `ui::theme` の適用タイミング（Step 4 / Phase 8）
