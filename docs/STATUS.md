# 進捗と引き継ぎ

最終更新: 2026-12-03
最終実装コミット: `364c576`（Phase 2 Step 1 まで。`git log -1` で確認）
テスト: `cargo test` は 45 件 + doctest 2 件。clippy と fmt も通る。

実装計画は `docs/PLAN.md`。このファイルは「今どこまで終わっていて、次に何をするか」を新しいセッションに引き継ぐためのもの。

## 現在のフェーズ

**Phase 2（TUI の骨組み）Step 1 完了。** Phase 0（準備）、Phase 1（ドメイン）、Phase 2 Step 1（`app` の骨格、keymap、Home 画面、イベントループ）まで完了。次は Step 2（Play 画面とサンプル問題）。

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
  - `Screen`: `Home` / `Play`。データを持たない enum（Step 2 で見直す）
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
  - Play では Esc と Ctrl+C だけ。Enter は Step 2 で質問送信に使うため、まだ割り当てていない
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
- メニュー操作（`j` / `k` / 矢印 / Enter）は Home のみ。Play の Enter は Step 2 で質問送信に使う
- イベントループは `lib.rs`。PLAN のモジュール構成では `app` がループを持つが、`app` が `ui` を呼ぶ逆向き依存になるため、composition root の `lib.rs` に残す。Effect を入れるときに再検討する
- UI の `ListState` は描画ごとに作る。`app::State` には持たせない
- Home のメニューは 80列で中央に 20列。`highlight_symbol("> ")` の2列を確保するため、幅は2より広くする
- UI 文字列はまだ英語のハードコード。`i18n::Text` と `ui::theme` は Step 4 で扱う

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
| `src/app/mod.rs` | `Screen`・`MenuItem`・`Action`・`State`・`update` と状態遷移 |
| `src/app/keymap.rs` | `KeyEvent` から `Action` への変換とテスト |
| `src/ui.rs` | Home / Play の描画と Home のスナップショットテスト |
| `src/logging.rs` | ファイルログの初期化と `LoggingError` |
| `src/domain/mod.rs` | ドメイン層のモジュール宣言 |
| `src/domain/puzzle.rs` | `PuzzleId`・`Language`・`Source`・`Puzzle`・`PuzzleError` と検証 |
| `src/domain/game.rs` | `Answer`・`Turn`・`GameStatus`・`Verdict`・`GameSession`・`GameError` とゲーム進行 |

## 決めたこと・注意点

- コード中のコメントとドキュメントコメントは英語。`docs/` と `AGENTS.md` は日本語
- UI 文字列はまだ英語のハードコード（Home のメニューとフッター）。`i18n::Text` と `ui::theme` は Step 4 で扱う
- Ctrl+C は keymap で全画面 `Action::Quit` に対応済み。raw mode では SIGINT が無効なので必要
- 終了判定は `State::should_quit()`。`quit` フィールドは private のまま
- `ListState` は UI の描画ごとに作る。`app::State` には入れない
- イベントループは `lib.rs`。`app` に移すと `app → ui` の依存が生まれるので、Effect を入れるときに置き場所を再検討する
- `src/snapshots/situation_puzzle_tui__ui__tests__renders_start_screen.snap` はテスト名変更後に残った未使用ファイル。現行は `renders_home_screen.snap`。削除してよい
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
cargo run
```

`cargo run` は Home で `q` / Esc、どの画面でも Ctrl+C で終了する。Home では `j` / `k` / 矢印で選択、Enter で決定する。Play は仮画面で、Esc で Home に戻る。

## 次にやること（Phase 2 Step 2）

Step 1 は完了。次は Play 画面とサンプル問題。

1. Play の状態の形を決める。`Screen::Play(PlayState)` にするか、`State` に `play: Option<PlayState>` を持たせるか。
   - 前者は Play なのにセッションがない状態を作れない。`Screen` が `Copy` でなくなるので、keymap の引数を `&Screen` にする必要がある
   - 後者は keymap を変えずに済むが、Play と `None` の組み合わせを自分で守る必要がある
2. ハードコードしたサンプル問題を用意し、Play を開いたときに `GameSession` を開始する
3. 1行入力欄を作る（文字入力、Backspace、Enter で質問、Esc で戻る）
4. ダミーの出題者を入れる。まずは同期で固定の `Answer` を返し、Step 3 で `Effect` + `tokio` に置き換える
5. 質問と回答の履歴、ギブアップと真相の表示
6. Play 画面のスナップショット（日本語の問題文は Step 4 か Phase 2 の終わりで追加）

完了の目安: ハードコードした1問をダミーの回答で最後まで遊べ、Play 画面のスナップショットがある。

ヒントと最終解答の判定は Phase 5。Step 2 では質問とギブアップまでを動かす。

## 未決事項

Phase 1 の未決事項はすべて解消した。

- `PuzzleError`: 今は3つ。`InvalidUrl` は Phase 3
- `Verdict` の API: `submit_verdict` で決定・実装済み
- 問題 ID: UUID（Phase 3 で実装）
- 手入力 URL: 出典表示用に許可。取得はしない（Phase 3）
- `GameSession` の所有: `Puzzle` を所有する（呼び出し側が clone して渡す）

Phase 2 Step 1 の未決事項は解消した。Step 2 で決めることは `docs/PLAN.md` の「未決事項」と、実装中に相談する。主なものは次のとおり。

- `Screen` の形（`Screen::Play(PlayState)` か `State.play: Option<PlayState>` か）
- Play の入力キー（文字、Backspace、Enter、Esc）を `Action` にどう載せるか
- ダミー回答の遅延を同期で模擬するか、Step 3 で `tokio` を入れるか
- `i18n::Text` と `ui::theme` の適用タイミング（Step 4 / Phase 8）
