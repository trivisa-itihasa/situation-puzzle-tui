# 進捗と引き継ぎ

最終更新: 2026-11-29
最終コミット: `88fac19 refactor: add doc comments for main.rs and ui.rs`（Phase 1 Step 1 の変更は未コミット）

実装計画は `docs/PLAN.md`。このファイルは「今どこまで終わっていて、次に何をするか」を新しいセッションに引き継ぐためのもの。

## 現在のフェーズ

**Phase 1（ドメイン）進行中。** Phase 0（準備）と Step 1（`Puzzle` の型）は完了。次は Step 2 の `GameSession`。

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

## Phase 1 で決めたこと

- 判定の名前: 質問への回答4種は `Answer`（Yes / No / Irrelevant / Partially）、最終解答の判定は `Verdict`（Correct / Close / Incorrect）。PLAN.md も同じ呼び方に更新済み
- `PuzzleId` は `String` の newtype。ID の生成方法（Uuid か連番か）は Phase 3 で決める
- `Language` はまず `English` / `Japanese` の2つ
- `Puzzle` のフィールドは id・title・scenario・solution・hints・language・source の7つ。tags と created_at は Phase 3 で足す
- `Puzzle` のフィールドは private。`Puzzle::new` が trim と空文字の検証を行い、空のタイトル・問題文・真相を持つ `Puzzle` を作れないようにする
- ヒントは `Vec<String>`。trim して空のものは捨てる
- ゲーム状態は `GameStatus`（Playing / Solved / GaveUp）

## ファイルの役割

| ファイル | 役割 |
| --- | --- |
| `src/main.rs` | ログ初期化と `run()` の呼び出し、失敗時の終了 |
| `src/lib.rs` | `run()`、端末イベントループ、モジュール宣言 |
| `src/ui.rs` | 起動画面の描画とスナップショットテスト |
| `src/logging.rs` | ファイルログの初期化と `LoggingError` |
| `src/domain/mod.rs` | ドメイン層のモジュール宣言 |
| `src/domain/puzzle.rs` | `PuzzleId`・`Language`・`Source`・`Puzzle`・`PuzzleError` と検証 |

## 決めたこと・注意点

- コード中のコメントとドキュメントコメントは英語。`docs/` と `AGENTS.md` は日本語
- UI 文字列はまだハードコード（`"Press q or Esc to quit"`）。Phase 2 で `i18n` の `Text` enum に移す
- Ctrl+C は未対応。raw mode では SIGINT が無効なので、Phase 2 のキーマップで `KeyModifiers::CONTROL` + `Char('c')` を足す
- `main` のエラー表示は `Display` のみで、原因のチェーンは出ない。`color-eyre` 導入時にまとめて直す
- ログは UTC 基準。JST では日付が前日になることがある
- `cargo-insta` は未インストール。スナップショットの更新は `INSTA_UPDATE=always cargo test` で行う
- スナップショット（`.snap`）はコミットする。`*.snap.new` は `.gitignore` 済み
- `missing_docs` が有効。公開アイテムには `///`、モジュールには `//!` が必要（`/// !` と書くと別物になる）
- `cargo test` は clippy を回さない。コミット前に `cargo clippy --all-targets -- -D warnings` も実行する
- `Puzzle` の `PartialEq` は `id` を含む。中身が同じでも ID が違えば不一致になる
- clippy の suggestion がコンパイルエラーになることがある（`assert_eq!(slice, [])` は型推論に失敗）。適用前に必ずコンパイルで確かめる

## 確認コマンド

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

`cargo run` は `q` か `Esc` で終了する。

## 次にやること（Phase 1）

1. `Puzzle` の型 — 完了（上の「Phase 1 で完成したもの」）
2. `src/domain/game.rs` に `Answer`、`Turn`、`GameStatus`、`GameSession`、`GameError` を作る。`GameSession` は `Puzzle` を所有し、終了後の質問はエラーにする
3. 単体テストで「質問数の数え方」「ギブアップ後は質問できない」「正解後は質問できない」を表現する
4. `domain` から ratatui・tokio・reqwest に依存していないことを確認する

## 未決事項

`docs/PLAN.md` の「未決事項」を参照。Phase 1 で残っているのは次の2点。

- `PuzzleError` のバリエーション（空の URL や空の ID を弾くか、など）
- `GameSession` が `Puzzle` を所有するか、参照を持つか。所有（開始時に1回 clone）を推奨。参照にすると `GameSession<'a>` になり、`State` と `Effect` にライフタイムが伝播する