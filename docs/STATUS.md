# 進捗と引き継ぎ

最終更新: 2026-12-24
最終実装コミット: Phase 3 Step 3c-A の実装コミット（`0804971`）
テスト: `cargo test` は 98 件 + doctest 2 件。`cargo fmt --check` と `cargo doc --no-deps` は通る。`cargo clippy --all-targets -- -D warnings` は、未接続の `dead_code`（Step 3c-B で接続予定）に加えて `implicit_clone` と `doc_link_with_quotes`／`doc_markdown` が残っており赤（詳細は Step 3c-A の節）。

実装計画は `docs/PLAN.md`。このファイルは「今どこまで終わっていて、次に何をするか」を新しいセッションに引き継ぐためのもの。

## 現在のフェーズ

**Phase 2（TUI の骨組み）完了。** Phase 0（準備）、Phase 1（ドメイン）、Phase 2 Step 1（`app` の骨格、keymap、Home 画面、イベントループ）、Step 2a（`PlayState`、サンプル問題、Play 画面の描画）、cleanup（`ScreenKind`、Play テキストの `Line` 化、doc 修正）、Step 2b（2b-A: `PlayState` の入力編集、2b-B+C: `Action` / keymap / `update` の接続、2b-D: Ask 入力枠とカーソルの描画）、Step 2c（2c-A: `PlayState::submit_question`、2c-B+C: `Action::SubmitQuestion` と keymap / `update` の接続、ダミー回答は同期固定 `Irrelevant`、2c-D: チャット形式の履歴表示とスクロール）、Step 2d（2d-A: `PlayState::give_up`、2d-B+C: `Action::GiveUp` と Ctrl+G の keymap / `update` の接続、2d-D: 真相表示とフッター、終了後の入力欄の扱い）、Step 3a（3a-1: `PlayState` の保留中の質問と `Action::AnswerReceived`、3a-2: `update` が `Option<Effect>` を返す形と旧 `submit_question` の削除）、Step 3b（`tokio` 導入、`EventStream` と `select!` による非同期イベントループ、ダミー回答の `Effect` 実行）、Step 3c（回答待ち中の `Thinking...` 表示）まで完了。ハードコードした1問をダミーの回答で最後まで遊べるようになり、Phase 2 の完了目安を満たした。続けて Phase 3（保存と手動作成）に進み、決定済みのドメイン側の変更として Step 3a（`PuzzleId` の UUID 化）と Step 3b（`PuzzleError::InvalidUrl` の追加）まで完了した。本題の保存設計は、まず UI を触らず `storage` 層だけを作る方針に決め（Step 3c-A: DTO変換と `PuzzleRepository` trait）、実装まで完了した。次は Step 3c-B（`PuzzleRepository` の TOMLファイル実装）。

`PuzzleId` の UUID 化と `PuzzleError::InvalidUrl` の追加は実装済み。Editor の URL 手入力は Phase 3 の本題で実装する。決定は「Phase 1 で決めたこと」と Step 3c-A の「で決めたこと」に残してある。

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

## Phase 2 Step 2b-B+C で完成したもの

- `src/app/mod.rs`
  - `Action::Input(char)` と `Action::Backspace` を追加（doc は `Type a character on the Play screen.` / `Delete the last char on the Play screen.`）
  - `update` は `Screen::Play` のときだけ `push_char` / `backspace` を呼び、Home では無視する
  - 単体テスト2件: Play で `a`、`b` と入れ「ab」になり Backspace で「a」に戻ること（途中で assert）、Home では無視されること
- `src/app/keymap.rs`
  - Play では Ctrl / Alt なしの文字を `Input` に、Backspace を `Backspace` に変換する。Ctrl+C（`Quit`）と Esc（`Back`）は今までどおり
  - Play の `q` / `j` / `k` は `Input(...)` になった。矢印と Enter は Play では `None` のまま（Enter は 2c で使う）
  - doc を「On Play, char keys without Ctrl or Alt map to `Action::Input`, and `Backspace` maps to `Action::Backspace`」に更新
  - 既存テスト3件の Play 側の期待値を `None` から `Input(...)` に修正し、新規テスト4件を追加（通常文字と空白、SHIFT 付き大文字、Backspace の Play/Home 対比、Ctrl / Alt 付き文字は `None`）
- コミットは `app: add Input and Backspace actions` の1件。`Action` を足すと `update` の `match` が非網羅になるため、B と C は分けて緑を保てない

## Phase 2 Step 2b-B+C で決めたこと

- 入力の `Action` は `char` を1文字ずつ載せる。貼り付け用の `Input(String)` は今は作らない
- 修飾キーの判定は `CONTROL | ALT` のみ拒否し、SHIFT は通す。大文字は `Char('A')` + `SHIFT` として届く。Ctrl+C は `match` 前の早期 return で `Quit` が優先される
- `update` は `if let Screen::Play(play) = &mut state.screen` で Home を無視する。keymap に依存せず `update` 単体でも安全にする（メニュー操作の Home 限定ガードと同じ方針）
- この層のテストは「Action が `PlayState` に届くこと」を確かめる。`push_char` / `backspace` 自体は 2b-A のテストで済んでいるので重複させない

## Phase 2 Step 2b-D で完成したもの

- `src/ui.rs`
  - Play のレイアウトを本文 `Fill`、Ask 入力枠 `Length(3)`、フッター `Length(1)` の3行にした
  - Ask 枠は `Block::bordered().title(" Ask ")`。内側に `Paragraph` で `"> "` と入力文を `Span::raw` で借用のまま描く（`format!` は使わない）
  - カーソルは `frame.set_cursor_position((cursor_x, input_inner.y))`。列は内側の x + プロンプト幅2 + `UnicodeWidthStr::width(input)` を `saturating_add` で足す
- `Cargo.toml`: `unicode-width = "0.2.3"` を直接依存に追加（`Cargo.lock` には元からあった）
- テスト: `renders_play_screen` のスナップショットを更新（空の Ask 枠を追加）、`renders_play_with_japanese_input` を新規追加（日本語「あい」のスナップショットに加え、`cursor_visible()` と `cursor_position()` が `(8, 20)` になることを assert）
- コミットは `ui: render Play input line and cursor` の1件

## Phase 2 Step 2b-D で決めたこと

- 入力欄は1行ではなく、PLAN のモックどおり `Ask` の枠線ボックス（高さ3行）にした。2c で履歴欄を足すときのレイアウトに繋げる前提
- カーソル計算は小関数に切り出さず `render_play` の中にインラインした。スナップショット（バッファの文字）にはカーソル位置は写らないが、`TestBackend` は `cursor_position()` で位置を保持するので、統合テストで直接検証できる（当初の「切り出して単体テストする」案から変更）
- `u16::try_from(width).unwrap_or(u16::MAX)` を使う。`as u16` は pedantic の `cast_possible_truncation` で落ちる
- スナップショットの `Hidden by multi-width symbols: [(5, " "), (7, " ")]` は、全角文字が占有する2マス目の継続セル（空白）を省略した注記で、表示崩れではない。中身が空白以外なら後からの描画による上書きを疑う
- 長い入力が Ask 枠を超えたときの横スクロールや折り返しは未対応。カーソルは論理位置を指すので枠の外に出得る。2c 以降で扱う

## Phase 2 Step 2c-A で完成したもの

- `src/app/play.rs`
  - `PlayState::submit_question(answer: Answer) -> Result<(), GameError>`: 入力を clone して `GameSession::record_turn` に渡し、成功したときだけ入力を `clear()` する。doc の `# Errors` は `EmptyQuestion` と `AlreadyFinished` の両方を書く
- 単体テスト2件: 送信で履歴が増えて（質問文・回答を含む）入力が空になること、空白のみ（全角スペース含む）は `EmptyQuestion` で履歴が増えず入力が保持されること
- テスト: 65 件 + doctest 2 件。clippy、fmt、`cargo doc` も通る
- コミットは `app: add PlayState::submit_question` の1件
- まだ未接続: `Action` / keymap / `update` / UI には繋いでいない。送信の経路はこの時点では画面に出ない

## Phase 2 Step 2c-A で決めたこと

- 空チェックは `update` に重複させず、ドメイン層の `record_turn` の判定に任せる。`PlayState::submit_question` はその結果を伝播させるだけにする
- 入力は clone して渡し、成功時のみ `clear()` する。失敗時は入力が保持されるため、「空送信では何も起きない」が自然に成り立つ。`std::mem::take` で所有権を移す案は、失敗時に入力を戻す処理が必要になるため見送った
- 回答はメソッドの引数で受ける。ダミーかどうかの決定は呼び出し側（`update`）に置き、Step 3 で LLM の回答を受け取る形に繋げる

## Phase 2 Step 2c-B+C で完成したもの

- `src/app/mod.rs`
  - `Action::SubmitQuestion` を追加（doc は `Submit the current input as a question on the Play screen.`）
  - `update` は `Screen::Play` のときだけ `submit_question(Answer::Irrelevant)` を呼び、返ってきた `Err` は意図的に捨てる。Home では無視する
- `src/app/keymap.rs`
  - Play の Enter を `SubmitQuestion` に変換する（Home の Enter は `Select` のまま）。doc にも追記した
  - 既存テストを改名・更新し、Home と Play の Enter の対比を確かめるようにした
- `update` の単体テスト3件: 送信で履歴が増えて入力が空になること（質問文とダミー回答 `Irrelevant` を含む）、空送信と空白のみの送信は無視されること、Home では無視されること
- テスト: 68 件 + doctest 2 件。clippy、fmt、`cargo doc` も通る
- コミットは `app: add SubmitQuestion action` の1件。`Action` を足すと `update` の match が非網羅になるため、B と C は分けて緑を保てない

## Phase 2 Step 2c-B+C で決めたこと

- `Action` の名前は `SubmitQuestion`。Phase 5 で出る最終解答の送信と区別するため、`Submit` だけの名前は避けた
- ダミー回答は同期で固定 `Irrelevant`。キーワード判定は中途半端な精度の仕組みになるため作らない。`Effect` と `tokio` は Step 3 のまま据え置く
- `Err` の破棄は `let _ =` で明示する。空・空白のみ・終了済みは「何もしない」が正しい動きで、入力の保持は `PlayState` 側が保証する
- Home で無視されることは、状態全体の複製や等価性ではなく、観測可能な値（画面が `Home` のまま、終了していない）が不変であることで確かめる。`State` と `Screen` は `PartialEq` を持たず、`Copy` でもないため、全体の前後比較はしない
- この層のテストは「`SubmitQuestion` が `PlayState` に届き、ダミー回答が `Irrelevant` であること」を確かめる。`submit_question` 自体は 2c-A のテストで済んでいるため、空白時の入力保持はこの層では重複させない

## Phase 2 Step 2c-D で完成したもの

- `src/ui.rs`
  - Play のレイアウトを本文 `Length(5)`、履歴枠 `Fill(1)`、Ask 入力枠 `Length(3)`、フッター `Length(1)` の4行にした
  - 履歴は `Block::bordered().title(" History ")` の枠に、質問を右寄せ、回答を左寄せのチャット形式で描く。各行は借用の `Span::raw` / `Line` で組み立てる
  - 回答ラベルは `answer_label` で4種の大文字（`YES` / `NO` / `IRRELEVANT` / `PARTIALLY`）に変換する。戻り値は `&'static str`（リテラルから借りるため）、`match` はワイルドカードなしで網羅的に書く
  - スクロールは、履歴の論理行数（1ターン2行）から「表示できるペア分の偶数行」を引いた分を `Paragraph::scroll` のオフセットにする
  - フッターに `Enter ask` を足した
- テスト: `renders_play_screen` と `renders_play_with_japanese_input` のスナップショットを更新（空の履歴枠、新しいフッター）。`renders_play_with_history` と `renders_play_history_scrolls`（8ターン送信し、4ターン目からペア単位で見えること）を新規追加した
- テスト: 70 件 + doctest 2 件。clippy、fmt、`cargo doc` も通る
- コミットは `ui: render Play question history` の1件

## Phase 2 Step 2c-D で決めたこと

- 履歴枠は本文と Ask 枠の間に常時表示する。送信前後でレイアウトが跳ねないため。本文自体は今までどおり枠なしで、`Length(5)` 固定（タイトル・空行・問題文が折り返して最大3行まで入る想定）。狭い端末や低い端末への追随は未対応
- ターン間に空行は入れない。質問と回答の2行を1単位として扱い、スクロール量を表示できるペア分の偶数行に丸めることで、画面の途中でペアが切れないようにした。偶数行に収まらない余りは下端の空行になる
- スクロール量の計算は論理行数ベースである。長い質問が折り返すと実際の表示行数は論理行数より増えるため、オフセットが小さく最新行の下側が欠けることがある。折り返し込みの正確な計算は後の改善に回す
- カーソル計算は変更なし。Ask 枠は下部固定なので、日本語入力テストのカーソル位置 `(8, 20)` はそのまま維持された

## Phase 2 Step 2d-A で完成したもの（ギブアップ接続）

- `src/app/play.rs`
  - `PlayState::give_up() -> Result<(), GameError>`: `session.give_up()` への委譲だけ。doc の `# Errors` は `AlreadyFinished` を書く
- 単体テスト2件: `give_up_ends_the_session`（初回で `GaveUp` になる）、`rejects_second_give_up`（初回を `expect` で通してから2回目が `AlreadyFinished`）
- テスト: 当時 72 件 + doctest 2 件。clippy、fmt、`cargo doc` も通る
- コミットは `app: add PlayState::give_up` の1件
- まだ未接続: `Action` / keymap / `update` / UI には繋いでいない。ギブアップの経路はこの時点では画面に出ない

## Phase 2 Step 2d-A で決めたこと

- `give_up` は委譲だけにした。入力欄には触らない（クリアするか残すかは Step 2d-D で決める）
- 最初に書いたテストは「2回目」なのに初回呼び出しへ `Err` を期待して落ちた。初回を `expect("first give up")` で通してから2回目を確かめる形に直した（ドメイン側の `rejects_second_give_up` と同じ形）

## Phase 2 Step 2d-B+C で完成したもの（ギブアップ接続）

- `src/app/mod.rs`
  - `Action::GiveUp` を追加（doc は `Give up on the Play screen.`）
  - `update` は `Screen::Play` のときだけ `give_up()` を呼び、返ってきた `Err` は意図的に捨てる。Home では無視する
- `src/app/keymap.rs`
  - Play の Ctrl+G を `GiveUp` に変換する。arm は `Input` の arm の前に置き、doc にも追記した
  - テスト1件: Play では `Some(Action::GiveUp)`、Home では `None`、修飾なしの `g` は Play で `Action::Input('g')` のまま
- `update` の単体テスト2件: Play で `GaveUp` になり終了しないこと、Home では無視されること
- テスト: 75 件 + doctest 2 件。clippy、fmt、`cargo doc` も通る
- コミットは `app: add GiveUp action` の1件。`Action` を足すと `update` の match が非網羅になるため、B と C は分けて緑を保てない
- まだ未接続: UI は未対応。Ctrl+G しても画面は変わらず、フッターにも案内がない。真相表示は Step 2d-D

## Phase 2 Step 2d-B+C で決めたこと

- ギブアップは Step 3（`Effect` / `tokio`）より先に扱うことにした。Step 2d として A / B+C / D に分け、2d-D（真相表示とフッター、終了後の入力欄）までを先に閉じる
- 確認画面は挟まず Ctrl+G 一発で終了する（PLAN のモックどおり）。不可逆だが、Phase 2 では単純さを優先する
- `GiveUp` の arm は `Input` の arm の前に置いた。Ctrl 付きを弾く `Input` のガードに頼らず、優先順位がコードから読める
- `Err` の破棄は `let _ =` で明示する。終了済みなら何もしないのが正しい動き。2回目の拒否自体は 2d-A のテストで済んでいるため、この層では重複させない
- コミット前に、doc の割り当て説明でキー名が `Ctrl+C` になっている誤りをレビューで見つけて `Ctrl+G` に直した。テストと clippy は doc の意味の誤りまでは検出しない

## Phase 2 Step 2d-D で完成したもの（真相表示とフッター、終了後の入力欄）

- `src/app/play.rs`
  - `push_char` / `backspace`: `Playing` 以外は無視するガードを追加した
  - `give_up`: `session.give_up()?` の後、成功したときだけ入力をクリアする形にした
  - 単体テスト2件: `give_up_clears_the_input`、`ignores_input_after_give_up`
- `src/ui.rs`
  - `finished`（`status() != GameStatus::Playing`）を1回だけ作り、履歴・フッター・カーソル表示で共用する
  - 終了時は履歴の末尾に空行・`Solution:`・真相を足す。レイアウトは変えず、スクロール計算の対象に入る
  - フッターはプレイ中が `Enter ask · Ctrl+G give up · Esc back · Ctrl+C quit`、終了後は `Esc back · Ctrl+C quit`
  - カーソルは終了後に表示しない
- テスト: `renders_play_after_give_up` を新規追加（スナップショットで真相とフッター切り替えを確認し、`cursor_visible()` が false であることも assert する）。プレイ中のスナップショット4件はフッター更新で再生成した
- テスト: 78 件 + doctest 2 件。clippy、fmt、`cargo doc` も通る
- コミットは `ui: reveal the solution and lock the input after giving up` の1件とし、`app` と `ui` は分けないことにした

## Phase 2 Step 2d-D で決めたこと

- 真相の表示場所は履歴枠の末尾にした。本文枠は `Length(5)` 固定で余裕がなく、終了時だけ別の枠を足す案はレイアウトの分岐が増えるため見送った
- 終了後の入力無効化は `PlayState` に置いた（`update` や keymap ではなく）。空の Backspace を `backspace()` が吸収する既存の形と同じで、「終了したゲームでは入力を編集できない」を `PlayState` の不変条件として閉じられる
- ガードは `status() != GameStatus::Playing` で書いたため、`GaveUp` だけでなく将来の `Solved`（Phase 5）でもそのまま効く。真相表示とフッター切り替えも同じ条件にした
- `give_up` は成功したときだけ下書きをクリアする。失敗時は `?` で早期 return するため入力に触らない
- カーソル非表示は UI 側で決める。スナップショットにはカーソル位置が写らないため、`cursor_visible()` の assert が必須になる
- 履歴が多い状態で終了すると、真相ブロック3行で合計が奇数になり、スクロール量が奇数になって画面の上端でペアが切れることが判明した。これは「残っている小さな改善」に切り分けた
- コミットは `app` と `ui` に分けず1件にした。Step 2d-D は画面上の変化と入力ロックが一体のステップのため

## Phase 2 Step 3a-1 で完成したもの（保留中の質問）

- `src/app/play.rs`
  - `enum PendingRequest { None, Question(String) }`（private）と `pending` フィールドを追加した。初期値は `None`
  - `is_waiting()`: 保留中の質問があるかを `matches!` で判定する
  - `start_question() -> Option<String>`: 終了済み・回答待ち中・空白のみのときは `None`。それ以外は入力を trim して保留に入れ、入力欄をクリアし、質問文字列を返す
  - `record_answer(answer)`: `std::mem::replace` で保留を取り出してから記録する。保留なしなら `Ok(())` で何もしない。現在の入力欄には触らないため、待ち中に打った下書きが残る
  - `give_up()`: 成功時に保留もクリアする（下書きのクリアは従来どおり）
  - 単体テスト7件: 送信で保留と入力クリア、空白の拒否、待ち中の2回目無視、記録と待ち状態の終了、待ち中の下書き保持、保留なしでの無操作、ギブアップでの保留クリア
- `src/app/mod.rs`
  - `Action::AnswerReceived(Answer)` を追加した（`Answer` は `Copy` のため `Action` の derive はそのまま）
  - `SubmitQuestion` は `start_question()` の呼び出しに、`AnswerReceived` は `record_answer()` の呼び出しに置き換えた。どちらも `Err` や戻り値は `let _ =` で捨てている（`Effect` 化は 3a-2）
- `src/ui.rs`: 履歴系のスナップショットテストで、`SubmitQuestion` の後に `AnswerReceived(Answer::Irrelevant)` を挟むよう更新した
- コミットは `app: keep pending question until the answer arrives` の1件

## Phase 2 Step 3a-1 で決めたこと

- 回答待ちの持ち方は `Option<String>` ではなく `enum PendingRequest`（案 A）にした。Phase 5 で「ヒント待ち」「解答判定待ち」が増えたときも、バリアントを足せば排他状態を保てる
- 回答待ち中は Enter（2回目の送信）を無視する。入力欄は打てるままにし、回答が返っても下書きは消えない（`record_answer` は入力に触らない）
- 回答待ち中もギブアップ（Ctrl+G）できる。`give_up` が保留をクリアし、遅れて届く回答は「保留なし」として無視される。保留なしの `record_answer` はエラーではなく `Ok(())` で無視する形にした
- 質問の記録は「回答が返ってから1回」（方式 A。Phase 1 の決定）のまま。送信時に `record_turn` は呼ばない

## Phase 2 Step 3a-2 で完成したもの（`Effect`）

- `src/app/mod.rs`
  - `enum Effect { AskQuestion(String) }` を追加した。`Debug + Clone + PartialEq + Eq`（テストで戻り値を `assert_eq!` するため）
  - `update` の戻り値を `Option<Effect>` にした。`let mut effect = None;` を置き、`SubmitQuestion` の arm だけが `start_question().map(Effect::AskQuestion)` を入れ、最後に `effect` を返す形にした。他の arm は変更なし
  - doctest を `assert_eq!(update(&mut state, Action::Select), None);` に更新した
  - 送信テストで `Some(Effect::AskQuestion("a".to_owned()))` が返ることを assert するようにした
- `src/lib.rs`: 呼び出しを `let _ = app::update(&mut state, action);` にした。`Effect` の実行はまだ入れていないため、現時点では捨てている
- `src/ui.rs` と `src/app/mod.rs` のテスト: 裸の `update(...)` 文をすべて `let _ = update(...);` に統一した
- `src/app/play.rs`: 旧 `submit_question(answer)` とその単体テスト2件を削除した（同期ダミー回答の経路の撤去）
- clippy の `assert_is_empty` 10件を `assert_eq!(...)` の形に直した（新規テスト分も含む）
- テスト: 83 件 + doctest 2 件。clippy と fmt も通る
- コミットは `app: return an ask-question effect from update` の1件

## Phase 2 Step 3a-2 で決めたこと

- `update` の戻り値は `Vec<Effect>` ではなく `Option<Effect>` にした（副作用は高々1つ。2つ目が出てきたら `Vec` へ変える）
- `Effect` はデータとして返すだけにし、実行（少し待ってからダミー回答を返す）は Step 3b のイベントループで行う。Step 3a 時点の実アプリでは、質問を送信しても回答は返らず、ギブアップか画面遷移まで回答待ちのままになる
- テスト側の `let _ = update(...);` への変換は、行頭アンカーの置換で行った。関数定義や doctest、修飾付き呼び出しには触れない形で、結果はテスト内だけに効いた

## Phase 2 Step 3b で完成したもの（`tokio` と非同期イベントループ）

- `Cargo.toml`
  - `tokio = { version = "1.54.2", features = ["full"] }`、`futures = "0.3.34"` を追加した
  - `crossterm` に `event-stream` feature を有効化した
- `src/main.rs`
  - `#[tokio::main]` を付けた `async fn main` にし、`situation_puzzle_tui::run().await` を呼ぶ形にした。ログガードの保持場所は従来どおり `main`
- `src/lib.rs`
  - `run` と `run_loop` を `async fn` にした。`run` は `run_loop(...).await` の結果を保持し、終了後に `ratatui::restore()` する
  - 端末入力は `EventStream::new()` と `futures::StreamExt::next()` で非同期に読む。同期の `event::read()` は使わなくなった
  - イベントループは毎周、描画 → `tokio::select!` で「端末イベント」と「結果チャネル（`mpsc`）」のどちらかが来るまで待つ → `app::update` の順。両分岐を `Option<Action>` に揃えたため、結果側の `Action` は keymap を通さず直接 `update` に渡せる
  - 端末イベントの読み取りエラーは `return Err(error)` で伝播させる。キー以外のイベントとストリーム終了は `None` の `Action` として扱い、再描画して待機に戻る
  - `spawn_effect(effect, tx)`: `Effect::AskQuestion` を網羅 `match` で受け、`tokio::spawn` したタスクで `ask_dummy` を待ち、結果を `Action::AnswerReceived` としてチャネルに送る。送信失敗は `let _ =` で無視する（終了後に届く遅れた回答を拾わないため）
  - `ask_dummy(_question: String, delay: Duration) -> Answer`: `tokio::time::sleep(delay).await` の後、固定で `Answer::Irrelevant` を返す。呼び出し側は `Duration::from_millis(800)` を渡す。質問文は Phase 4 で LLM に渡すまで未使用（`_question`）
  - テスト1件: `#[tokio::test]` の `dummy_answer_is_irrelevant`（`Duration::ZERO` で待たずに `Irrelevant` が返ることを確認）。当時はテスト84件
- 手動確認済み: 質問を送信すると入力がすぐ空になり、約0.8秒後に履歴へ `IRRELEVANT` が増える。回答後に次の質問へ進める。回答待ち中の下書きは回答が返っても消えず、そのまま2問目を送信できる。回答待ち中の Ctrl+G では真相が表示され、遅れた回答で履歴が増えない。回答待ち中の Esc でも落ちない
- コミットは `app: run the question loop asynchronously` の1件（3b-A の非同期化と 3b-B の接続は分けずに1件にした）

## Phase 2 Step 3b で決めたこと

- runtime の作り方は案A（`#[tokio::main]`）にした。`main` は従来からログガードを持つ composition root で、`run()` を `async fn` にするだけで済む。`lib.rs` 内で `Builder::block_on` する案はボイラープレートが増えるため見送った
- 端末入力の非同期化は `EventStream` + `futures` の `StreamExt` にした。`spawn_blocking` で `event::read()` を別スレッドに逃がす案は、スレッドとチャネルの管理が増えるため見送った
- `Effect` の実行場所はイベントループのある `src/lib.rs`（composition root）に置いた。`spawn_effect` はループ内の小関数で、`app::update` は IO を実行せず `Effect` を返すだけの形を維持する。本物の出題サービスは Phase 4 で `services` 層に分ける予定
- 結果の戻し方は `tokio::sync::mpsc`（容量32）で `Action` を運ぶ形にした。保留中の質問は高々1件なので容量の意味は当面大きくない。送信側は `tx.clone()` を spawn するタスクに渡す
- ダミーの待ち時間は `ask_dummy` の引数 `delay` にした。テストでは `Duration::ZERO`、実アプリでは 800ms を呼び出し側で渡し、テストを遅くしない
- 遅れた回答の安全性は Step 3a の決定に乗る。ギブアップ時は保留がクリアされ（`record_answer` は無操作）、Esc で Home に戻ると `PlayState` は drop され、Home への `AnswerReceived` は `update` で無視される
- 学習中の出来事: `async fn` の呼び出しは `Future` を作るだけで実行されず、`.await` が必要。`next()` は `EventStream` 自体のメソッドではなく `StreamExt` トレイトのメソッドなので import が要る。`#[cfg(test)] use super::*;` の書き間違い（`mod tests` の括りなしにルートで `super::` を参照）でエラーになった
- 3b-A 時点の手動確認で「全角文字は何回 Enter しても消えない」と見えた現象はバグではなく、半角の質問送信後に回答待ち（保留中）となり、2回目の送信が無視されて下書きが保持される仕様だった。3b-B で回答が返るようになり解消した
- `tokio` の `features = ["full"]` は当面の仮置き。実際に使う機能（マクロ、runtime、`time`、チャネルなど）が揃った時点で、必要な feature だけに絞る（候補は `macros` / `rt-multi-thread` / `time` / `sync` など）。絞り込みはビルドエラーを見ながら行い、Phase 4 で `reqwest` を入れる前後で再検討する

## Phase 2 Step 3c で完成したもの（回答待ちの表示）

- `src/ui.rs`
  - `render_play` の履歴行の組み立てで、`finished` でない場合に `play.is_waiting()` なら末尾へ `Thinking...` の行を1行足す形にした（`if finished { ... } else if play.is_waiting() { ... }`）
- テスト: `renders_play_while_waiting` を新規追加した。Select → `a` 入力 → `SubmitQuestion`（`AnswerReceived` は送らない）で描画し、履歴枠内の `Thinking...` と空の Ask 枠をスナップショットで確認。当時はテスト85件
- コミットは `ui: show thinking while waiting for an answer` の1件

## Phase 2 Step 3c で決めたこと

- 表示場所は履歴の末尾にした。PLAN のモック（履歴枠内の `Thinking…`）に合わせた形で、レイアウトは変えない。スピナーやアニメーションは `Tick` の導入が必要なため今は入れず、静止した文字列だけにした
- 優先順位は真相表示 > 回答待ち表示。両者が同時に出ることはない（ギブアップ成功時に保留はクリアされる）ため、`else if` で問題ない
- 履歴が多いターン数で回答待ちになると行数が奇数になり、ペア単位スクロールが上端で切れる可能性がある点は、既知の「残っている小さな改善」に残した（スクロール量を偶数に丸める修正は今回入れていない）

## Phase 3 Step 3a で完成したもの（PuzzleId の UUID 化）

- `Cargo.toml`: `uuid = { version = "1.29.3", features = ["v4"] }` を追加した
- `src/domain/puzzle.rs`
  - `PuzzleId::new`（任意の文字列を受け付ける公開コンストラクタ）を削除した。作り方は `generate()`（`Uuid::new_v4()` を文字列化）と `parse(&str) -> Result<Self, PuzzleError>`（`Uuid::parse_str` で検証し、`to_string()` の正規形で保持する）の2つだけにした
  - `PuzzleError::InvalidId` を追加した（表示は `id must be a UUID string`）。`PuzzleError` の説明は「`Puzzle::new` が拒否する理由」から「新しい `PuzzleId` と `Puzzle` が拒否される理由」に広げた
  - `Puzzle::new` の `# Errors` は従来どおり（`InvalidId` は返さない）
  - `as_str` の doctest を `parse` の例に書き換えた
- 呼び出し側の置換: `src/app/play.rs` の `sample_puzzle()` は固定 UUID 文字列の `parse(...).expect(...)` に、`src/domain/game.rs` のテストと `puzzle.rs` のテストは固定 ID ヘルパー `test_id()` の形にした。旧 `ids_with_same_value_are_equal` は削除した
- テスト3件を追加した: `generated_ids_are_unique_and_round_trip_through_parse`、`parse_normalizes_uppercase_uuid_to_lowercase`、`parse_rejects_non_uuid_text`。当時はテスト87件 + doctest 2件
- コミットは `domain: store puzzle ids as uuids` の1件

## Phase 3 Step 3a で決めたこと

- `PuzzleId::new` は非公開にし、`generate` と `parse` だけをコンストラクタにした。「常に正規形の UUID である」を型で保証するため。`PuzzleId` は `String` の newtype のまま（`as_str` とファイル名のため。Phase 1 の決定どおり）
- `parse` の戻り値は `Option<Self>` ではなく `Result<Self, PuzzleError::InvalidId>` にした。失敗は `EmptyId` のような細分化はせず `InvalidId` の1種に寄せる
- `parse` して `to_string()` し直すことで、大文字混じりなどの表記ゆれは小文字・ハイフンありの正規形に揃う。等価性とファイル名が一致する
- `sample_puzzle()` とテストは `generate()` ではなく固定 UUID 文字列の `parse` で決定的にした

## Phase 3 Step 3b で完成したもの（InvalidUrl の追加）

- `Cargo.toml`: `url = "2.5.9"` を追加した
- `src/domain/puzzle.rs`
  - `Puzzle::normalize_source(source) -> Result<Source, PuzzleError>`（private ヘルパー）を追加した。`Manual` / `Generated` は素通しし、`Web` は trim してから `Url::parse` し、scheme が `http` / `https` のときだけ通して、`parsed.to_string()` の正規形で保存する。parse 失敗と scheme 不正はどちらも `InvalidUrl` に寄せる
  - `Puzzle::new` の `source` フィールドを `Self::normalize_source(source)?` にし、最後のフィールドに置いた
  - `PuzzleError::InvalidUrl` を追加した（表示は `source URL must be http or https`）。`Puzzle::new` の doc の `# Errors` にも追記した
- テスト5件を追加した（`puzzle_with_source` ヘルパーも追加）: `accepts_http_and_https_source_urls`（正規化で末尾スラッシュが付くことも確認）、`rejects_ftp_source_urls`、`rejects_malformed_source_urls`（空文字・空白のみ・scheme なし）、`blank_title_is_reported_before_invalid_url`、`generated_source_is_accepted`。合計92件 + doctest 2件
- コミットは `domain: validate web source urls` の1件

## Phase 3 Step 3b で決めたこと

- URL は元の文字列ではなく正規化形を保存する（例: `https://example.com` → `https://example.com/`）
- 検証順序はタイトル → 問題文 → 真相 → URL とし、`blank_title_is_reported_before_invalid_url` で固定した
- 空文字も `InvalidUrl` に含める（`EmptyUrl` は作らない。Phase 1 の決定どおり）。`url::ParseError` の詳細はドメイン層に持ち込まない
- `Source::Web { url: String }` のままにした（`Url` 型にする案は見送り。Phase 1 の決定どおり）
- `url` クレートは純粋なパースで IO を伴わないため、`domain` 層の「IO なし」のルールに反しない

## Phase 3 Step 3c-A で完成したもの（DTO変換と trait）

- `Cargo.toml`: `serde`（`derive` feature）と `toml` を直接依存に、`tempfile` を dev 依存に追加した
- `src/lib.rs`: `pub mod storage;` を追加した
- `src/storage/mod.rs`（新規）
  - `PuzzleFile`: TOML 表現用の DTO（検証なしの素の入れ物）。フィールドは `id`・`title`・`scenario`・`solution`・`hints`・`language`・`source` で、`Puzzle` と同じ形だが全て `String` / `Vec<String>`。「domain に serde を付けない」ための間の中間構造体
  - `SourceFile`: `#[serde(tag = "type", rename_all = "lowercase")]` の内部タグ付き enum（`manual` / `generated` / `web { url }`）
  - `PuzzleFile::from_puzzle(&Puzzle) -> Self`: アクセサから DTO へコピーする。`hints` は `to_vec()`、`language` はファイル用の小文字列（下記）にする
  - `PuzzleFile::to_puzzle(&self) -> Result<Puzzle, StorageError>`: `PuzzleId::parse(&self.id)?` と `Puzzle::new(...)?` を通す。trim・空判定・URL正規化はドメイン側に任せ、ここでは再実装しない。全体を `Ok(Puzzle::new(...)?)` で包む（`Puzzle::new` の `PuzzleError` を `?` で `StorageError` に変換してから取り出す）
  - 変換ヘルパー: `language_to_string`（`"english"` / `"japanese"`）、`parse_language`（trim して小文字化してから判定し、未知は `UnknownLanguage`）、`source_to_file` / `source_from_file`
  - `StorageError`: `InvalidPuzzle(#[from] PuzzleError)` と `UnknownLanguage(String)` の2つ（`thiserror`、今は `PartialEq` 付き）
  - `PuzzleRepository` trait: 同期 trait で、`save` / `load` / `list` / `delete`。doc に約束を書いた（下記）
- テスト6件を追加した: `round_trips_a_manual_puzzle`、`round_trips_a_web_puzzle`、`round_trips_a_japanese_puzzle`、`to_puzzle_rejects_an_invalid_id`、`to_puzzle_rejects_an_unknown_language`、`to_puzzle_rejects_a_blank_title`。合計98件 + doctest 2件
- コミットは `storage: add puzzle file conversion and repository trait` の1件（`0804971`）
- まだ未接続: ファイルIOは一切ない。`PuzzleFile` と変換関数は private のため、テスト以外から使われず clippy の `dead_code` が出る（Step 3c-B でリポジトリ実装から使うと解消する予定）。このほかに `to_puzzle` 内の `to_owned()` に対する `implicit_clone` 4件と、`save` の doc の `['StorageError']` に対する `doc_link_with_quotes`／`doc_markdown` が残っており、Step 3c-B の前に直す

## Phase 3 Step 3c-A で決めたこと

- 次の1ステップは画面を含めず `storage` 層だけにする（Library / Editor はその後）。保存の往復を先にテストで固定してから画面に繋ぐ
- `Puzzle` への `tags` と `created_at` の追加は後回しにする。`Puzzle::new` のシグネチャ変更を避け、必要になったら DTO に `#[serde(default)]` で後付けできる形にする
- serde は `domain` に付けず、`storage` 側の DTO で変換する。ファイルから直接 `Puzzle` を作ると `Puzzle::new` の検証を迂回できるため
- 保存場所は、問題を `data_dir/puzzles/<uuid>.toml`（1問1ファイル）、設定を `config_dir/config.toml` と決めた。config の中身は LLM 設定が必要になる Phase 4 で実装する（場所だけ先に決めた）
- trait は同期で始める。小さいファイルの読み書きに `async` の理由がないため
- trait の約束: `save` は同じIDがあれば置き換える。`load` は存在しなければ `Ok(None)`。`list` は未保存なら空を返し、保存済みはID順に並べる。`delete` は存在しなくても成功する（何度呼んでもよい）
- `language` はファイル上は小文字の `"english"` / `"japanese"` で持ち、LLM プロンプト用の `Language::as_str()`（`"English"`）とは分ける。読み込み時は trim と小文字化で表記ゆれを吸収する
- `to_puzzle` は `&self` を受け取り、フィールドを clone して `Puzzle::new` に渡す形にした（`self` を消費する案は `into_puzzle` と改名する案もあったが、借用のまま使える形を選んだ）。そのため `SourceFile` にも `Clone` を付けた

## Phase 1 で決めたこと

- 判定の名前: 質問への回答4種は `Answer`（Yes / No / Irrelevant / Partially）、最終解答の判定は `Verdict`（Correct / Close / Incorrect）。PLAN.md も同じ呼び方に更新済み
- `PuzzleId` は `String` の newtype。問題 ID は UUID にする（Phase 3 Step 3a で実装済み）
- `Language` はまず `English` / `Japanese` の2つ
- `Puzzle` のフィールドは id・title・scenario・solution・hints・language・source の7つ。tags と created_at は Phase 3 で足す
- `Puzzle` のフィールドは private。`Puzzle::new` が trim と空文字の検証を行い、空のタイトル・問題文・真相を持つ `Puzzle` を作れないようにする
- ヒントは `Vec<String>`。trim して空のものは捨てる
- ゲーム状態は `GameStatus`（Playing / Solved / GaveUp）
- `GameSession` は `Puzzle` を所有する（参照にしない）。`State` と `Effect` にライフタイムを伝播させないため
- 質問の記録は「回答が返ってから1回」にした（方式 A）。回答待ちの質問は Phase 2 の `State` が持ち、LLM が失敗したら捨てる
- `record_turn` の判定は「終了済み → 空質問」の順。終了後は空文字でも `AlreadyFinished`
- 質問は `impl Into<String>` で受け、trim 済みの `String` を `Turn` に保存する。`turns()` は `&[Turn]` を返す
- 問題 ID は UUID。Phase 3 Step 3a で `uuid`（v4）を追加し、`PuzzleId::generate` と `PuzzleId::parse` を実装した。`PuzzleId` は `String` の newtype のまま（`as_str` とファイル名のため）。`EmptyId` は作らず、失敗は `InvalidId` の1種に寄せる。任意の文字列を受け付ける `PuzzleId::new` は非公開にした
- Editor で出典 URL を手入力できるようにする。出典の表示用で、ページ取得はしない。取得は Discover（Phase 6）に任せる
- URL は `url::Url` でパースし、`http` / `https` のみ許可する。`PuzzleError::InvalidUrl` を Phase 3 Step 3b で追加した。空も `InvalidUrl` に含め、`EmptyUrl` は作らない。保存は元の文字列ではなく正規化形にする
- `PuzzleError` は当時3つ（`EmptyTitle` / `EmptyScenario` / `EmptySolution`）のままにしていたが、Step 3a で `InvalidId`、Step 3b で `InvalidUrl` を追加し、計5つになった
- `Source::Web` は `String` のまま。`Source::Web { url: Url }` に変える案は、型で守れるが変更が大きいので見送り。Phase 3 で必要なら再検討する
- Editor では URL を取得しない。取得する場合は Discover の取得経路を使い、SSRF・タイムアウト・サイズ制限を入れる（Phase 6）
- `uuid` と `url` は Phase 3 Step 3a / 3b で `Cargo.toml` に追加した。どちらも IO を伴わないパース・生成のみで、`domain` 層のルールに反しない

## ファイルの役割

| ファイル | 役割 |
| --- | --- |
| `src/main.rs` | ログ初期化、`#[tokio::main]` の runtime 上で `run().await` を呼び、失敗時は終了 |
| `src/lib.rs` | `run()`（async）、非同期イベントループ（`EventStream`、`select!`、結果チャネル）、`Effect` の実行（`spawn_effect`）、ダミー回答（`ask_dummy`）、モジュール宣言 |
| `src/app/mod.rs` | `Screen`・`ScreenKind`・`MenuItem`・`Action`（`Input` / `Backspace` / `SubmitQuestion` / `AnswerReceived` / `GiveUp` 含む）・`Effect`・`State`・`update`（`Option<Effect>` を返す）と状態遷移 |
| `src/app/keymap.rs` | `ScreenKind` と `KeyEvent` から `Action` への変換とテスト（Play では Ctrl+G が `GiveUp`） |
| `src/app/play.rs` | `PlayState`（入力編集と終了後のガード、`PendingRequest` の保留、`start_question` / `record_answer`、`give_up`（成功時に下書きと保留をクリア））・サンプル問題と Play の状態 |
| `src/ui.rs` | Home / Play の描画（Play は本文・履歴・Ask・フッター、終了時は履歴末尾に真相表示、回答待ち中は履歴末尾に `Thinking...`）、`answer_label` とスナップショットテスト |
| `src/logging.rs` | ファイルログの初期化と `LoggingError` |
| `src/storage/mod.rs` | `Puzzle` と TOML 表現の DTO 変換（`PuzzleFile` / `SourceFile`）、`StorageError`、`PuzzleRepository` trait（ファイルIOの実装は Step 3c-B） |
| `src/domain/mod.rs` | ドメイン層のモジュール宣言 |
| `src/domain/puzzle.rs` | `PuzzleId`（`generate` / `parse`）・`Language`・`Source`・`Puzzle`（URL の検証と正規化）・`PuzzleError` と検証 |
| `src/domain/game.rs` | `Answer`・`Turn`・`GameStatus`・`Verdict`・`GameSession`・`GameError` とゲーム進行 |

## 決めたこと・注意点

- コード中のコメントとドキュメントコメントは英語。`docs/` と `AGENTS.md` は日本語
- UI 文字列はまだ英語のハードコード（Home と Play）。`i18n::Text` と `ui::theme` は Step 4 で扱う
- Ctrl+C は keymap で全画面 `Action::Quit` に対応済み。raw mode では SIGINT が無効なので必要
- 終了判定は `State::should_quit()`。`quit` フィールドは private のまま
- `ListState` は UI の描画ごとに作る。`app::State` には入れない
- イベントループは `lib.rs`。`app` に移すと `app → ui` の依存が生まれるため。`Effect` の実行（`spawn_effect`）も `lib.rs` に置き、`app::update` は副作用を実行せず `Effect` を返すだけにする（Step 3b で確定）
- 未使用だった `renders_start_screen.snap` は削除した。現行は Home、Play、日本語入力、履歴あり、履歴スクロール、ギブアップ後、回答待ち中の7つのスナップショット
- `Screen` は `Box<PlayState>` を持つ。`State` のサイズは小さく、パターンでは deref される
- `State` と `Screen` は `PartialEq` を持たない。画面の判定は `matches!` を使う
- `State::screen()` は `&Screen` を返す。`update` では `match &state.screen` と代入を同じ arm に書ける（NLL が効く）
- `ScreenKind` は `Screen` の種類だけを持つ `Copy` の enum。`Screen::kind()` が唯一の対応箇所
- keymap は `ScreenKind` を値で受け取る。`&Screen` を受け取るとテストで `PlayState` が必要になる
- Play のテキストは `Text` / `Line` で借用のまま組み立てる。`format!` は使わない
- `update` の `Next` / `Previous` / `Select` は Home 限定。Play では無視される（`menu_actions_are_ignored_on_play_screen`）
- Play の枠は `frame.render_widget(block, frame.area())` を忘れると消える。`INSTA_UPDATE=always` の後は `.snap` を必ず読む
- Play のフッターはプレイ中が `Enter ask · Ctrl+G give up · Esc back · Ctrl+C quit`。Enter で質問を送信でき、入力は Ask 枠に表示され、カーソルが入力の末尾に追随する。終了後は `Esc back · Ctrl+C quit` に切り替わる。長い入力の横スクロールは未対応
- Play では文字キー（`q` / `j` / `k` を含む）が `Input` になる。Home 専用のメニューキーは画面で振り分ける。Ctrl / Alt 付き文字は `Input` にならない（Ctrl+C は `Quit`）
- Enter は画面で割り当てる。Home では `Select`、Play では `SubmitQuestion`。送信は `PlayState::start_question` が保留に入れ、`update` は `Effect::AskQuestion` として返す（3a-1 / 3a-2）。記録は回答到着後の `AnswerReceived` で行う。空白のみの送信や回答待ち中の送信は何もしない（入力は保持される）。旧来の同期ダミー回答（`update` がその場で記録する形）は撤去した。`Effect` の実行は Step 3b で `lib.rs` の `spawn_effect` が行い、ダミー回答は約800ms待って `Irrelevant` を返す
- 非同期イベントループは `#[tokio::main]`（`src/main.rs`）+ `EventStream` / `StreamExt::next` + `tokio::select!` + `mpsc` チャネル（Step 3b）。読み取りエラーはループから伝播させ、キー以外のイベントは `None` の `Action` として無視する。`tokio` の `full` feature は仮置きで、必要なものだけへ絞る作業が残っている（Phase 4 の `reqwest` 導入前後で再検討）
- 回答待ち中（`PlayState::is_waiting()`）は履歴の末尾に `Thinking...` を表示する（Step 3c）。真相表示が優先され、両者は同時に出ない。スピナーは未導入
- 履歴は質問を右寄せ、回答を左寄せにしたチャット形式。スクロールは質問と回答のペアが切れないよう偶数行単位に丸める。長い質問の折り返し込みの表示行数計算と、狭い・低い端末での本文高さの追随は未対応
- 回答ラベルは `answer_label` が返す大文字の `&'static str`。色や記号は `ui::theme` を入れる Step 4 で扱う
- Ctrl+G でギブアップできる（`Action::GiveUp`、確認画面なし）。終了時は履歴の末尾に真相が表示され、入力は `PlayState` で無効化され（`push_char` / `backspace` が `Playing` 以外を無視する）、ギブアップ時に下書きもクリアされる。カーソルも出ず、フッターの案内も減る。`finished` は `status() != Playing` なので `Solved` 後も同じ扱いになる想定
- 終了時の真相ブロックは3行のため、履歴が多いと合計行数が奇数になり、スクロール量も奇数になって画面上端で質問と回答のペアが切れることがある。「残っている小さな改善」を参照
- 入力幅とカーソル列は `unicode-width` で計算する（`len()` や `chars().count()` を使わない）。プロンプト幅2は `Span::raw("> ")` と一致させる
- `TestBackend` のスナップショットはカーソル位置を含まない。位置の検証は `cursor_position()` の assert で行う
- スナップショットの `Hidden by multi-width symbols` の注記は、全角文字の継続セル（空白）の省略を知らせるもので正常。空白以外が隠れている場合は上書きバグを疑う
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
- `PuzzleId` は正規形の UUID 文字列だけを保持する。作り方は `generate` と `parse` のみで、`new` は非公開。`parse` は表記ゆれを正規形に寄せる（Step 3a）
- `Source::Web` の URL は `Puzzle::new` で検証・正規化される（`http` / `https` のみ許可し、保存は正規形。空も `InvalidUrl`。検証順序はタイトル → 問題文 → 真相 → URL）。Editor の URL 手入力は Phase 3 の本題で実装し、ページ取得はしない（Step 3b）
- `uuid` と `url` は直接依存（Step 3a / 3b で追加）。どちらも IO を伴わない
- `record_turn` は `question.into()` で `String` を所有してから `trim()` する。`trim()` は元の `String` を借りる `&str` を返すので、`trimmed` を使う間は元の `String` を drop できない
- `domain` は ratatui・tokio・reqwest に依存していない（`src/domain` を検索して確認済み）
- `storage` の DTO は検証を持たない。読み込み時は必ず `PuzzleId::parse` と `Puzzle::new` を通すので、壊れたファイルから不正な `Puzzle` は作れない（Step 3c-A）
- `PuzzleRepository` trait は同期。約束は「`save` は同IDを置き換える、`load` はなければ `None`、`list` はなければ空でID順、`delete` はなくても成功」（Step 3c-A で doc に固定）
- `StorageError` は今は `InvalidPuzzle` と `UnknownLanguage` の2つで `PartialEq` が付いている。Step 3c-B で `std::io::Error` を含むバリアントを足すときは `PartialEq` を外す必要があり、そのとき拒否テストは `assert_eq!` から `matches!` に変える予定
- Step 3c-A 時点の clippy は赤。`dead_code` は Step 3c-B の接続で解消予定で、`to_puzzle` 内の `implicit_clone`（`to_owned()` → `clone()`）と `save` の doc のリンク表記は Step 3c-B の前に直す

## 確認コマンド

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo doc --no-deps
cargo run
```

`cargo doc` は warning が出ないことも確認する。`cargo run` は Home で `q` / Esc、どの画面でも Ctrl+C で終了する。Home では `j` / `k` / 矢印で選択、Enter で決定する。Play はタイトルと問題文、履歴枠、Ask 入力枠を表示し、文字を打つと入力が増え、Backspace で消え、カーソルが入力の末尾に来る。Enter で質問を送信すると保留に入って入力欄はクリアされ、履歴の末尾に `Thinking...` が表示される。約0.8秒後にダミー回答 `IRRELEVANT` が履歴に増え、`Thinking...` は消える。回答待ち中も次の下書きを打て、その下書きは回答が返っても残る。次に Enter を押すと2問目を送信できる。Ctrl+G は回答待ち中もでき、遅れて届く回答で履歴が増えることはない。Ctrl+G でギブアップすると、履歴の末尾に `Solution:` と真相が表示され、入力欄は無効化されてカーソルも消え、フッターが `Esc back · Ctrl+C quit` になる。Esc で Home に戻る。

## 次にやること（Phase 3 Step 3c-A 完了後）

Phase 2 は Step 3c まで完了し、閉じた。Phase 3 では Step 3a（UUID 化）、Step 3b（`InvalidUrl` の追加）に続き、本題の保存設計を Step 3c-A（DTO変換と trait）と 3c-B（TOMLファイル実装）に分けた。3c-A まで完了した。

1. Phase 3 Step 3c-B（次にやること）
   - `TomlPuzzleRepository`（ディレクトリを `PathBuf` で受け取る）を実装し、`PuzzleRepository` の `save` / `load` / `list` / `delete` を TOML ファイル1問1ファイルで提供する。`load` と `list` のファイル読み込みは `read_puzzle` のような小関数に切り出す
   - `StorageError` に、パスと `#[source]` を持つ IO・parse・encode のバリアントを足す（`PartialEq` は外し、拒否テストは `matches!` に変える）
   - Step 3c-A の clippy 残件を直す（`implicit_clone`、`save` の doc、`dead_code` は接続で解消）
   - `tempfile` の一時ディレクトリでテストする: 保存→読み込みの往復、`<uuid>.toml` というファイル名、存在しないIDで `None`、ID順の `list`、未保存で空、同IDの上書き、削除、`.toml` でないファイルの無視、壊れた TOML でエラー
   - 既定の保存ディレクトリ（`ProjectDirs` の `data_dir/puzzles`）の解決は、画面接続のときに composition root で行う
2. Library と Editor の画面。Editor には複数行の入力欄が必要
   - `config.toml` の中身は Phase 4 で実装する（場所は `config_dir/config.toml` と決定済み）
   - `Puzzle` への `tags` と `created_at` は後回し（3c-A で決定）

ヒントと最終解答の判定は Phase 5。`i18n::Text` と `ui::theme` は Step 4（Phase 8 の仕上げでも扱う）。

## 残っている小さな改善（任意）

- 長い質問が折り返したときの履歴スクロール量の正確な計算（2c-D で未対応として切り分け済み）
- 履歴が多い状態でギブアップすると、真相表示で履歴に3行増えるためスクロール量が奇数になり、画面の上端で質問と回答のペアが切れることがある（2d-D で判明）。真相ブロックの行数を偶数に寄せるか、スクロール計算を見直す。回答待ち表示（3c）でも行数が奇数になるため、同じ問題に含まれる
- `tokio` の `features = ["full"]` を、実際に使う feature だけに絞る（Phase 4 で `reqwest` を入れる前後で再検討する。絞り込みはビルドエラーを見ながら行う）

## 未決事項

Phase 1 の未決事項はすべて解消した。

- `PuzzleError`: 今は5つ（`InvalidId` / `EmptyTitle` / `EmptyScenario` / `EmptySolution` / `InvalidUrl`）。Step 3a / 3b で追加済み
- `Verdict` の API: `submit_verdict` で決定・実装済み
- 問題 ID: UUID（Step 3a で実装済み）
- 手入力 URL: 出典表示用に許可。検証と正規化は Step 3b で実装済み。Editor の手入力画面と取得なしの扱いは Phase 3 の本題
- `GameSession` の所有: `Puzzle` を所有する（呼び出し側が clone して渡す）

Phase 2 Step 1、Step 2a、2a 後の cleanup、2b、2c、2d、3a、3b、3c と Phase 3 Step 3a、3b、3c-A の未決事項は解消した。この後に決めることは `docs/PLAN.md` の「未決事項」と、実装中に相談する。主なものは次のとおり。

- Play の文字入力・Backspace・Enter を `Action` にどう載せるか → `Action::Input(char)` / `Action::Backspace` / `Action::SubmitQuestion` で実装済み（2b-B+C、2c-B+C）。貼り付け用の `Input(String)` は作らない。ギブアップは `Action::GiveUp`（Ctrl+G）で実装済み（2d-B+C）
- ダミー回答を同期で返すか、Step 3 で `tokio` を入れるか → Step 3b で `tokio` を導入して接続済み（`#[tokio::main]`、`EventStream`、`select!`、`mpsc`、`tokio::spawn`）。本物の LLM への差し替えは Phase 4
- ギブアップを 2c の残りとして先に扱うか、Step 3 の後に回すか → Step 3 より先に Step 2d として扱うことに決定（2026-12-11）。2d-A / B+C / D は完了し、Step 2d は閉じた
- `tokio` の feature をいつ絞るか → `full` は仮置き。必要なものだけに絞る作業を「残っている小さな改善」に残した（Phase 4 の `reqwest` 導入前後で再検討）
- Phase 3 の保存設計: Step 3c-A で分割と設計を決定し、DTO変換と trait を実装済み。残りは Step 3c-B のリポジトリ本体、既定パスの解決と画面接続、Editor の複数行入力をどう作るか
- `i18n::Text` と `ui::theme` の適用タイミング（Step 4 / Phase 8）
