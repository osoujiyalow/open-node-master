# 開発記録 / Development progress

## 11A　実行ごとの状態管理 / Run-local state

10.9 を起点に、[正式要求](requirements/operation-specs.md)の VAR-001〜009 に共通するエンジン API を追加。既存の .onm 形式を維持し、エディターに状態操作の画面を追加した。ロードマップの各 OS での動作確認は引き続き独立して実施する。

- [StateRun](../crates/onm-engine/src/state.rs) を実行ごとに作り、開始前に define で型・初期値・履歴長を登録する。bind は指定した範囲だけを検索する。共有状態も実行終了時に破棄する。
- set は版が一致した場合だけ確定する。update は一つの状態をロックして計算し、成功した値だけを履歴に反映する。コールバックは純粋な計算に限定する。同一スレッドでの再入を拒否する。別スレッドの状態操作を待つとデッドロックし得る。
- delayed(0) は現在値、履歴不足は None。reset は更新の確定を待って初期値に戻し、履歴を消去して版を進める。retire 後の読書きは拒否する。

Create a StateRun per execution. Define typed slots before starting workers and bind by exact scope. Use set for version-checked writes and update for serialized, pure calculations. Never wait on other state operations inside a callback. Failed updates preserve the last commit. Reset clears history and advances the version. Retiring a slot invalidates outstanding handles.


## 11A　統合 / Integration

[操作例と仕様](phase11a.md)を参照。実行セッションは計画済みサブグラフを呼び、更新成功時のみ次状態と公開ポートを返す。CLI とエディターで共通の操作列を実行し、値変更通知と版を別々に表示する。イベント登録・解除・抑止、終了保留、個別待機解除は Rust API。汎用イベント配線の UI は今回の範囲に含まない。

The CLI and offline editor execute the same transition plans. State changes are committed only on success. Typed events, exit coordination and targeted cancellation are available to Rust callers. The editor shows state changes and protects active IME composition. A general event wiring UI is still pending.

## 検証 / Verification

- cargo fmt --all -- --check
- cargo clippy --workspace --all-targets --locked -- -D warnings
- cargo test --workspace --locked
- python3 docs/requirements/check.py
- python3 tools/test_state.py
- python3 editor/build.py
- python3 editor/test_state.py
- python3 editor/test_input_events.py

Rust 258 件合格。シナリオ 4 の並行更新、失敗、再読出、初期化を実グラフで検証。積算例の 7 操作で変更通知は 4 件。Chromium の IME 模擬試験は並行ビルド中のタイムアウト後、単独再実行で日英各 100 回合格。試験 11 の Windows 実機・列挙型は未確認。

All 258 Rust tests passed. The accumulator emitted four notifications over seven steps. Chromium tests passed in isolation after timeouts during parallel builds. Windows IME and enum cases still require verification.

## 11　OS 別検証 / Platform checks

[2ff3f1c の GitHub Actions](https://github.com/osoujiyalow/open-node-master/actions/runs/50754616331) で Ubuntu・macOS・Windows の全 3 ジョブが成功。Rust の整形、静的検査、テスト、CLI 起動、日本語パスと日英診断を確認した。Windows GNU クロスビルドは別途 Linux 上で生成した。実機の日本語 IME・実機器・モバイル OS の確認はこの結果に含まれない。

All three native CI jobs passed on commit 2ff3f1c, including the CLI test with Japanese paths. This does not verify desktop IMEs, physical devices, mobile platforms or the separate Windows GNU cross-build.

## 11B　診断と通信の回復 / Diagnostics and recovery

[仕様と使い方](phase11b.md)。ERR-001・003〜009 の API と模擬通信試験を追加。読取の再試行は明示指定時に限り、送信の再実行を防止する。次の作業は複数診断をグラフ実行側と日英表示に接続し、後始末失敗を主原因とともに検証すること。

Added diagnostic and recovery APIs with simulated instrument tests. Next, connect multi-error reporting to graph execution and bilingual presentation, and test failures during cleanup.

11B のローカル検証は Rust 275 件合格、失敗・除外なし。整形と Clippy も通過。模擬ストリームで部分書込み、タイムアウト、分割された UTF-8、改行を含む上限を試験した。

All 275 local Rust tests passed with no ignored tests. Formatting and Clippy passed. The simulated stream covered partial writes, timeouts, split UTF-8 and the newline-inclusive frame limit.

## 11C　複数診断 / Multiple diagnostics

[再現用サンプルと動作範囲](phase11c.md)。純粋演算だけの段階で発生した複数のエラーと、後始末中のエラーを通常実行の CLI・エディターに表示。独立ノードは既存の安定 ID 順とし、ファイル保存前後とワーカー数 1・2・4 で主原因が変わらないことを確認した。混在する段階、デバッグ実行の範囲は個別資料を参照。

Rust 284 件合格。整形、Clippy、日英の Chromium オフライン試験で、並行計算の複数診断、後始末失敗、HTML に似たノード ID の文字列表示、正常実行後のエラー消去を確認した。

The CLI and editor now retain the primary error and related failures, including nested cleanup. The 284 Rust tests, formatting, Clippy and bilingual browser diagnostics passed. Next are stable enum item IDs and selection alignment.

## 11D　列挙と整列 / Enum selection and alignment

[操作例](phase11d.md)。v2 で列挙選択と列挙分岐を直接配線。選択 ID 2 の日本語名を変更し、順序を入れ替えて英語で再読込しても選択と出力 42 が維持される。選択項目の削除は未解決として扱う。左揃えは配置だけを変更する。

Rust 294 件とスキーマ 9 件が合格。Chromium で列挙項目の IME 確定、遅延通知を日英各 100 回、再読込、削除、サブグラフ化、左揃えを検証した。Windows 実機 IME の候補ウィンドウは未確認。

The v2 direct enum wire preserves IDs through rename, reorder and language changes. The Rust and schema suites passed with 294 and 9 tests respectively. Chromium coverage includes simulated composition, extraction and alignment. Native Windows IME testing is still pending. Next are wire routes and graph-local annotations.

## 11E　配線と注釈 / Routes and annotations

[操作例](phase11e.md)。ED-018 の中継点と ED-019 の注釈を配置に保存する。サブグラフの依存先も含めた書き出しと取り込み、複製、サブグラフ化、履歴を確認した。ED-002 のノード削除時には対応する配置も削除し、同期・時間モニターの切断も修正した。

Rust 294 件、スキーマ 9 件が合格。Chromium で日英それぞれ 100 回の疑似 IME 操作、保存・再読込、全サンプルの実行を確認した。言語切り替えを含むブラウザー試験の操作待ちを 5 秒から 30 秒へ延長した。個々の変換操作の 2 秒判定は維持。実機 IME は未確認。

The editor preserves graph-local waypoints and notes across library round trips. Browser checks covered repeated composition in both languages, undo, duplication, extraction and disconnecting timing and stream monitors. The CLI and MCP binaries remain at 11D. The next engine increment covers one-shot waits for subscriptions.

## 11F　購読イベントの待機 / Subscription waits

[実行例](phase11f.md)。CTL-006 に対応する Rust API を追加。状態保持サブグラフの積算結果 42 を受信し、次の待機で 100 ns に仮想時刻を進めると期限切れが 1 回だけ発生する。解除と再登録、同値・抑止、取消と期限の競合、実行終了、複数購読の値共有を含む 8 件を追加し、Rust 合計 302 件が合格した。

The engine exposes one-shot waits for a subscription set. The state example receives 42 and times out once on the next wait. The 302 passing Rust tests include eight new integration cases. No graphical wait node or automatic wall clock is included. Next is scenario 7 for CSV column means.

## 11G　測定表の列平均 / CSV measurements

[操作例](phase11g.md)。受入シナリオ 7 の列平均 1.875 と表示 1.88、同じ形の複数表の行別平均、行・列の不一致、空入力を検証した。UTF-8、引用符と改行、数値の厳密な変換、偶数丸め、日英診断の試験を追加した。入力変更時は実行中の計算を中断して前の結果を消す。11E の操作パネル試験は高負荷時に 5 秒で期限切れとなり、30 秒に変更して同じ HTML で再試験し合格した。

The standalone CSV calculator and CLI share Rust parsing and aggregation. All 312 Rust tests and 9 schema tests passed. Offline Chromium verified the sample, invalid UTF-8, stale results and 201-row pagination. General-purpose table wiring and file handles are still pending. Scenario 8 covers time axes and FFT round trips next.

## 11H　波形と周波数変換 / Waveforms and FFT

[操作例](phase11h.md)。シナリオ 8 の 4 点で相対時刻 [0, 0.25, 0.5, 0.75] 秒、CLI で最大往復誤差 0 を確認した。非 2 冪長は同じ長さの変換を返す。開始時刻の 1 ns 繰り上げ、1904 年基準と Unix 基準の変換、間隔 0 のとき変換呼出し 0 回、欠測で線を分ける表示を試験した。

Rust 326 件、スキーマ 9 件が合格。Chromium で日英表示、欠測、空の軸、ページ切替、処理取消を確認した。実機への接続は行っていない。

The bundled waveform panel passed the offline browser test in both languages. Rust coverage includes arbitrary-length transforms and epoch boundaries. The panel remains separate from graph wiring. Next is authorization for simulated device operations with independent grants.

## 11I　操作権限 / Operation permissions

[模擬試験](phase11i.md)。シナリオ 10 の 3 操作と許可 4 通りを検証。実行または機器の許可が欠ける場合は接続・送信とも 0 回。期限切れ、取消、通信断の模擬試験でも接続後のローカル停止は 1 回。Rust 334 件とスキーマ 9 件が合格した。

All 334 Rust and 9 schema tests passed. The new host API covers synchronous simulated operations only. Legacy methods and physical devices were untouched. Next is scenario 9 for moving and undoing graph edits via MCP.

## 11J　配置と権限 / Layout and grants

[操作手順](mcp.md)。シナリオ 9 をローカル MCP サーバーで確認。座標 (20,40) を (35,28) に移動し、v2 保存結果の差が対象の x・y だけであることを確認。別セッションで再読込し実行結果を比較した。元のセッションの取消で座標は復元され、版番号は進み、実行許可は復活しない。機器操作は公開せず、模擬アダプターの呼び出し回数は [11I](phase11i.md) で検査した。

Rust 344 件、スキーマ 9 件、Python MCP クライアント 6 件とサーバーの標準入出力試験が合格。

The local stdio test verified denial under read-only access, a coordinate-only saved diff, reopening, unchanged outputs and in-memory undo. Position queries require both read and edit. No hardware was accessed. Rust, schema and Python client suites passed with 344, 9 and 6 cases respectively.

## 11K　同期収録 / Synchronized capture

[模擬計測手順](phase11k.md)。シナリオ 1 の出力と画像を世代ごとに照合。再トリガ例では 46 ms と 90 ms に 1 回ずつ確定し、連番 7 から 10 の間に欠番 2 件を記録。期限切れ例は 80 ms に開始、100 ms で 2 標本だけ生成して停止・解放し、確定は 0 件。複数タスクの後処理では取得順の逆順で全件試行し、主因と関連診断を分けた。

Rust 363 件とスキーマ 9 件が合格。Chromium で日英の同期収録、64 ビットの連番、IME、取消、既存 DAQ、ライブ CSV と再実行を確認した。実機の制御やカメラ接続は対象外。

The virtual acquisition test joined images and completion notices by generation, kept partial progress on timeout and verified cleanup. The browser tests used the bundled WASI engine and simulated events. Next is scenario 6 for strict UTF-8 conversion and substring operations.

## 11L　UTF-8 とバイト列 / UTF-8 and bytes

[操作例](phase11l.md)の A😀B は 3 文字（Unicode スカラー値）、6 バイト。文字位置 1 から 1 文字を取得すると 😀、バイト位置 1 から 1 バイトなら 240 となる。不正な UTF-8 は先頭の不正位置を報告する。MCP で新しい演算を加える場合、適用時に形式を更新し、取消で元の版に戻す。

Rust 370 件、スキーマ 10 件、MCP 通信、Chromium の UTF-8、数値、同期収録、総合試験が合格。IME はイベント模擬で、実機の日本語入力は未確認。

The example distinguishes scalar positions from byte offsets. The offline tests cover invalid byte drafts, Japanese and English editing, and simulated IME composition. Native IME testing remains open. Next is the comparison and subgraph validation portion of scenario 5.

## 11M　補正と比較 / Correction and comparison

[比較の例題](phase11m.md) で u8 の 255 に i8 の −1 を加え、i16 の 254 を得た。254 以上は真、255 以上は偽。通常のサブグラフ呼出しで 2 本の線を外すと、実行前に端子 ID を両方報告する。配列からの読出しは 11N で扱う。

Rust 377 件、スキーマ 10 件が合格。オフライン Chromium で日英の例題、未接続時の診断と取消、UTF-8 と数値の保存・再読込を確認した。

The CLI and browser returned identical thresholds. Missing required inputs prevented execution, and undo restored the example. The scalar comparison covers LOG-005. Optional argument omission remains positional and trailing.

## 11N　多次元配列と補正 / Array correction in a subgraph

[例題 tensor](phase11n.md) でシナリオ 5 を通した。位置 [1,0] の 255 を 1 度読み、補正後の 254 を 2 つのしきい値と比較した。位置 [2,0] では軸 0 のエラーで加算・比較を行わず、補正入力が未接続なら読出し回数が 0 になることをデバッガで確認。末尾が空軸の場合は、先行軸の積だけが u64 を超えても総要素数は 0 となる。

Rust 385 件、スキーマ 12 件が合格。CLI と日英のオフライン Chromium で補正結果を照合し、添字の範囲外、形状の誤り、未接続と取消を確認した。

Scenario 5 passed with typed numeric arrays. Full indexing returns a scalar and partial indexing retains the remaining axes in order. Shapes and indices are static decimal strings in v2. Tensor values are produced at runtime. The text converters reject unsupported branches.

## 11O　行列操作 / Matrix operations

[例題 matrix](phase11o.md) の 2 行 3 列の配列で各軸長 [2,3] と総要素数 6 を取得した。3 行 2 列に転置したときの先頭行は [1,4]、形状変更では [1,2] になる。形状変更で要素数が変わる場合は SHAPE として拒否。空軸を含む行列の転置は、他の軸が u64 の最大値でも空のまま形状を交換する。

Rust 391 件とスキーマ 12 件が合格。CLI で転置と形状変更の要素順を照合した。

The CLI reports the shape and element count with exact unsigned integers. Transposing a rank-two tensor swaps coordinates, while reshaping preserves row-major order. Both operations preserve the numeric element type.

オフライン Chromium で日英の行列操作、サブグラフ、形状の不一致と取消、全例題、IME イベント模擬を確認した。

## 11P　日本語のケース編集 / Japanese case editing

[確認手順](phase11p.md)。選択中の文字列を変換し始めて取り消すと元の文字列が消えた問題と、変換中のクリックが実行を開始した問題をオフライン Chromium で再現し、修正を確認した。複数の欄の変換通知が重なった場合と、動作中の処理を停止した場合も試験した。文字列ケース名の CR・LF・CRLF は無編集の適用と保存・再読込で保持。出力型の不一致と、既定値がない列挙分岐の不足は別の診断として適用前に示す。

Rust 391 件とスキーマ 12 件が合格。日英の入力試験は Chromium の入力 API とイベント模擬を用いた。Windows の日本語 IME での実機確認は引き続き必要。

The offline tests cover replacement cancellation, overlapping fields, stopping a running job, mixed output types, missing enum cases and line endings. The native Windows portion of scenario 11 remains open.

## 11Q　配列の編集 / Editing tensors

[例題 tensor_edit](phase11q.md) で 2 行 3 列を 7 で初期化。別の配列 [[1,2],[3,4]] で位置 [1,0] を 9 に置換しても、元の配列と行反転・列反転の入力には 3 が残る。CLI と Rust で実行結果を確認した。

Rust 401 件、スキーマ 12 件が合格。単独で実行できる初期化を 2 個並べ、合計が 64 MiB を超えた場合、実行並列度 1 と 4 で同じ LIMIT 診断になった。デバッガで両ノードとも未開始と確認。サブグラフ内の上限超過は呼出し経路 run/maker@1/fill を表示した。

The tests verify immutable replacement, row and column reversal, and allocation limits before any fill starts. Nested allocation errors report the caller and subgraph version.

オフライン Chromium の日英 UI で配列編集、上限超過、取消、行列操作、全例題、IME イベント模擬を確認した。

## 11R　範囲抽出・挿入・連結 / Tensor ranges

[例題 tensor_ranges](phase11r.md) で、列 1 から末尾までを抽出し [[2,3],[5,6]] を取得した。挿入は [1,2,3,4]、列方向の連結は [[1,3],[2,4]]。CLI と Rust で照合した。取り出す個数の 0 と末尾までの指定を区別し、残りを超えた場合には該当軸を報告する。

Rust 410 件、スキーマ 13 件が合格。空の列と連結したときも u64 の最大値を失わず、同じ配列を両方の入力にしたときは連結結果に含まれる入力 2 個分の要素数とバイト数を検査した。

The example uses a null count for the remainder of an axis. The tests check bounds, empty sides, exact integer payloads, allocation before execution, and consistent serial and parallel results after reopening the document.

Chromium で日英の範囲指定、境界エラーと取消、既存の配列編集、全例題、IME イベント模擬を確認した。

## 11S　数値列の順序 / Numeric sequence order

[例題 tensor_order](phase11s.md) の [3,1,2,1] で昇順 [1,1,2,3]、降順 [3,2,1,1]、右回転 [1,3,1,2]、重複除去 [3,1,2] を得た。正負のゼロ、f32 への丸めで同値になる要素、64 ビット整数の端点、空列と最小の移動量も試験した。重複除去では先に現れた値を残す。

Rust 420 件とスキーマ 13 件が合格。並べ替えと重複除去は作業領域を実行前に予約する。型付きベクトル定数の非有限値は先頭の該当位置を示して実行前に拒否する。

The tests cover stable ascending and descending order, signed rotation, first-occurrence deduplication and preflight allocation. NaN policies inside the operators were tested in memory. Project files still reject nonfinite literals.

日英 Chromium で昇順・降順、回転、重複除去、取消、部分配列、全例題と IME イベント模擬を確認した。

## 11T　削除と行列分離 / Removing elements and splitting matrices

[例題 tensor_split](phase11t.md) で [1,2,3,4] の位置 1 から 2 個を削除し、主出力 [1,4] と追加出力 [2,3] を得た。行列の列 1 を取り出した結果は [2,5]、残りは [[1,3],[4,6]]。入力の異なる 2 回のサブグラフ呼出しで出力が混ざらないことを確認した。

Rust 431 件、スキーマ 14 件が合格。実行並列度 1 と 4 の詳細実行で複数の独立した境界エラーを同順に報告し、既存の通常実行は先頭の診断を返した。旧形式で同名の追加出力を使う呼出しも試験した。

The primary wire carries the remainder. The removed port returns the selected sequence, row or column from that invocation. Budget tests cover both outputs, including an unwired secondary result and explicit port copies.

日英 Chromium で行・列の切替、末尾の 0 個削除、追加出力、取消、既存の範囲操作、全例題、IME 模擬を確認した。

## 11U　最大値・最小値と位置 / Extrema and indices

[例題 tensor_extrema](phase11u.md) の [5,1,5,1] に対し、最大値 5 と位置 0、最小値 1 と位置 1 を取得した。値は u8、位置は u64。最大・最小が複数ある場合は最初の位置を選び、正負のゼロが同値なら最初の符号を保持する。

Rust 441 件、スキーマ 15 件が合格。CLI で 4 出力を確認。極小 f32 の十進文字列が収まるメモリを予約し、2 つの独立した空列を同時に評価したときは両方の診断を記録する。

The example returns four values from a single scan of a rank-one numeric tensor. Tests cover empty input, ties, floating-point precision and unsigned integer limits. Project files reject nonfinite literals before the operation starts.

日英 Chromium で極値と端子切替、空入力、取消、行・列の分離、全例題、IME イベント模擬を確認した。

## 11V　配列と文字列の検索 / Numeric and text search

[例題 find](phase11v.md) で [4,2,4] の位置 1 から 4 を検索すると位置 2、😀aあa の位置 2 から a を検索すると位置 3 になる。文字列末尾の位置 4 からは未検出。配列では格納値を比較し、表示桁で丸めない。文字列では Unicode スカラー位置を使い、正規化を行わない。

Rust 449 件、スキーマ 16 件が合格。CLI で 3 つの結果を照合した。検索結果は実行中にのみ生成する値で、位置 0 と未検出を区別する。

The literal search returns a scalar index. Array lookup compares at stored precision without a tolerance. Optional indices can be returned by a subgraph, but cannot be declared as its input parameters or saved as constants.

日英 Chromium で位置 0 と未検出の表示、端子ヘルプ、検索のサブグラフ化と保存・再読込、極値、全例題と IME 模擬を確認した。

## 11W　値の比較 / Comparing values

[例題 relations](phase11w.md) で i8 と u8 の 7 を比較し、CLI で一致・以上・以下だけが true になることを確認した。日英 Chromium では左辺を −1、8 に変更し、i64 と u64 の混在を拒否した後の取り消しも確認した。Rust 456 件、スキーマ 16 件が合格。

All six comparisons preserve integer precision. Text equality compares the original Unicode sequence. Optional indices distinguish no match from position zero. Enum and array comparisons remain outside this implementation.

## 11X　範囲判定と条件選択 / Bounds and selection

[例題 bounds](phase11x.md) で区間 [2,5] に対する 5 の判定は true、6 の制限結果は 5、選択結果は 7 と CLI で確認した。Rust 466 件、スキーマ 17 件が合格。両端が同じ場合、上下限が逆の場合、選ばれない側の失敗やメモリ予約を試験した。

Bounds use the common type of all three original inputs. The range test has independent inclusion flags. Clamp uses a closed interval. Select waits for both candidates and reports either failure. Enum selection remains unsupported.

日英 Chromium で上限を除くと判定が false、選択値が 9 になること、制限値は 5 のままであること、上下限の逆転を取り消せることを確認した。

## 11Y　論理演算とビット演算 / Boolean and bitwise operations

[例題 logic](phase11y.md) で true と false の論理積は false、論理和と排他的論理和は true、true の否定は false。CLI で u8 のビット積 12、排他的論理和 165、反転 254 も確認した。Rust 475 件、スキーマ 17 件が合格。日英 Chromium で入力端子数、型の推定、数値と真偽値の混在拒否、異なる整数幅の拒否と取り消しを確認した。

Both inputs must arrive even if one boolean determines the outcome. Tests cover all eight signed and unsigned integer types. The warning-only test extracts a failure flag via the Rust API. Extracting this flag inside a graph remains pending.

## 11Z　ビットシフト・回転・抽出 / Unsigned bit operations

[例題 bits](phase11z.md) の CLI 結果は u8 の 129 から左シフト 2、右回転 192、182 から位置 2、長さ 3 の抽出で 5。Rust 483 件、スキーマ 18 件が合格。最大の u64 を回転量にした場合、64 ビット全幅の抽出、範囲外の失敗も確認した。

Unsigned inputs retain their original width. Shifts reject distances at least as large as the width, while rotations take the distance modulo the width. The example uses direction-neutral labels so changing a direction keeps the diagram accurate.

日英 Chromium で回転・シフト方向の切り替え、範囲外の BIT_RANGE と取り消しを確認した。

## 11AA　間引きとチャネル分離 / Sampling and channel separation

[例題 stride](phase11aa.md) は 0 から 4 の 5 点を使う。CLI で開始 0、間隔 2 の結果は [0,2,4]、2 チャネル分離では [0,2,4] と [1,3] の全 5 点を確認した。Rust 490 件とスキーマ 19 件が合格。空列、最大の u64 の間隔、未配線の出力も含むメモリ上限を試験した。

Stride accepts a signed start and an unsigned step. Channel separation preserves the final partial group. The count is a saved setting capped at 1,024 channels. Both operations currently accept rank-one numeric tensors.

日英 Chromium で 3 チャネルへ変更し、追加出力を ch1 から ch2 に切り替えると [2] が得られた。取り消し、間隔 0 の診断、既存の行列分離も確認した。

## 11AB　文字列の編集 / Text editing

[例題 text_edit](phase11ab.md) は先頭の全角空白と末尾の半角空白を除去して「測定」を 2 件置換する。CLI の大文字化結果は「STRASSE ABC測 ABC測」。Rust 500 件、スキーマ 20 件が合格。結合濁点のある文字と合成済みの文字、語末のギリシャ文字、空の検索語、16 MiB の境界も試験した。

Replacement counts non-overlapping matches in the original text. Case conversion follows Unicode rules independent of the UI language. Only the selected ends are trimmed, so internal whitespace is preserved.

日英 Chromium の入力欄で「か＋結合濁点」と「が」を続けて入力し、合成済みの「が」だけが置換されること、件数 1 と取り消しを確認した。

## 11AC　選択マスクと全要素判定 / Masks and all-elements tests

[例題 mask](phase11ac.md) で [7,8,7] の両端を選択し、CLI で値 [7,7] と添字 [0,2] を確認した。Rust 514 件、スキーマ 21 件が合格。全軸の判定、空配列、長さ不一致の診断、100 万要素の保存と再読込を検証した。値側は 1 次元数値配列に限定し、真偽値配列のサブグラフ引数は未対応。

The editor checks the total displayed boolean tensor length before expanding the output JSON. The limit is one million elements. If indentation pushes a saved document past 8 MiB, the encoder retries in compact form with the same canonical node order and final newline.

日英 Chromium で全選択・全解除・元添字の追加端子を確認した。長さが違う入力では両方の長さを表示し、取り消しで再実行できた。

## 11AD　商と余り、単項演算 / Integer division and unary operations

[例題 div_rem](phase11ad.md) の CLI で i8 の −7 を 3 で割ると、既定の丸めは商 −2、余り −1。符号反転と絶対値はどちらも 7、−4 の逆数は −0.25 になった。Rust 523 件とスキーマ 22 件が合格した。

Integer division checks the common integer type and both outputs before publishing a result. The tests cover mixed signs, the smallest signed integer, zero divisors, non-finite values and the sign of floating-point zero.

日英 Chromium で床方式の商 −3・余り 2 とゼロ除算を確認した。負のゼロの保存・再読込・取り消し、JSON.rawJSON がない場合の文字列との区別、選択マスクも確認した。

## 11AE　実数関数 / Real functions

[例題 real_math](phase11ae.md) で 2 の 3 乗が 8、底 2 の対数が 3 に戻ることを CLI で確認した。Rust 533 件、スキーマ 23 件が合格。日英 Chromium では右クリックと設定欄の両方から底の配線を解除し、自然対数 ln(8) になることを確認した。逆三角関数の切り替え、定義域外の拒否、取り消しも確認した。

The new functions take finite f64 inputs and use radians. The tests cover signed zero at the square-root boundary, exponential underflow, overflow, finite tangents near a pole, and the closed domains of asin and acos.

## 11AF　丸め・切り上げ・切り捨て / Rounding

[例題 rounding](phase11af.md) の CLI で 2.5、3.5、−2.5 の偶数丸めは 2、4、−2 になった。−1.2 は切り上げで −1、切り捨てで −2。Rust 540 件、スキーマ 23 件に合格。日英 Chromium で −0.5 の丸め結果が負のゼロであること、整数入力の拒否と取り消しを確認した。

The three rounding operations return f64. Tests cover both neighbors of an exact tie, the last half-integer before 2⁵², subnormal numbers, signed zeros, finite extremes and rejection of non-finite input.

## 11AG　乱数列の再現 / Reproducible simulation draws

[例題 random_uniform](phase11ag.md) の CLI でシード 0 の最初の値は 0.8833108082136426。直接接続と保存状態からの再開の両方で次の値が 0.43152799704850997 になった。Rust 547 件、スキーマ 25 件が合格。シード 0 の独立な 1,000 個の系列をビット比較し、500 個目の状態を保存・再読込して残りの 500 個を再現した。

SplitMix64 version 1 is for simulation only. The state port connects directly to the next draw. The long sequence tests use the Rust API. Subgraph parameters and loop-carried values cannot yet take a generator state.

英語の長いラベルで確認欄の幅がゼロになる問題を修正。オフライン Chromium で、日英双方の未対応版の置き換え確認、取り消しと日本語名の再読込を検証した。

The offline editor test now checks explicit replacement of an unsupported RNG version in both languages. Browser IME tests use simulated input. Native Windows IME remains unverified.

## 11AH　複素数の合成と分離 / Complex numbers

[例題 complex](phase11ah.md) では CLI が実部 3、虚部 −4 を返した。Rust 557 件とスキーマ 26 件が合格。f32 の負のゼロと非正規化数をビット比較し、異なる精度を合成する場合の f64 への拡張も検証した。

The runtime API keeps a finite real component intact when the imaginary component is NaN. Project literals remain finite. Extended complex precision is diagnosed on load. Complex subgraph parameters are not yet supported.

日英の複素数操作、乱数再開、全例題、UTF-8 保存と模擬 IME の確認も通過。Offline Chromium passed the complex, RNG and general browser suites.

## 11AI　配列の構築と補完 / Stacking and padding arrays

[例題 stack](phase11ai.md) で [1,2] と [3] を積むと、通常の構築は入力 1 で SHAPE。補完値 0 なら第 2 行は [3,0]、有効マスクは [真,偽] になる。日英の画面で補完値の変更と端子追加、取り消しを確認。Rust 570 件、スキーマ 28 件が合格。

Stacking accepts numeric scalars or numeric tensors of one type. The padded operation returns a valid mask. Shape scanning has a separate 64 MiB budget, including repeated empty inputs. The search test now covers both add and tensor_stack_padded for the substring ADD.

## 11AJ　固定小数点 / Fixed-point numbers

[例題 fixed_point](phase11aj.md) の小数部 2 ビットで、i8 の −5 は −1.25、u8 の 255 は 63.75 になった。Rust 579 件とスキーマ 30 件が合格。8、16、32、64 ビットの符号付きと符号なしで、最小値・最大値・符号付きなら −1、符号なしなら 1 の 3 原値について、許される小数部ビット数をすべて試した。

All 720 CLI results matched Python Fraction(raw, 2**f) exactly, including the signed and unsigned 64-bit extremes. Fixed-point construction and selection are supported. Direct fixed-point literals and subgraph parameters remain unsupported.

ブラウザーで文字列の継承メソッド fixed と固定小数点の型を区別し、通常の数値入力を含む部分を「計算」として切り出せるよう修正した。模擬計測 400 標本の配列を渡す試験では再読込後の配線と結果が一致した。

Offline Chromium passed the full example suite, simulated IME input, fixed-point checks, stacking and subgraph extraction after the String.prototype.fixed regression was corrected.

## 11AK　ビット集合 / Bit sets

[例題 bit_set](phase11ak.md) の位置 [0,2,2] と幅 4 で CLI が 0101 を返した。先頭ゼロ、重複、範囲外の位置、取り消しを検証。Rust 589 件、スキーマ 31 件、日英ブラウザーでのビット集合・固定小数点・全例題の試験が合格した。

The bit set preserves its declared width up to one million bits. Debug previews shorten long values while final outputs retain all bits. Chromium exercised simulated IME events and UTF-8 round trips. Native Windows IME remains unverified.

## 11AL　パスの判定 / Path classification

[例題 path](phase11al.md) の CLI で POSIX の ../data は相対、/data は絶対と判定した。Windows の C:\計測\..\data は絶対と判定し、日本語と親ディレクトリ表記を維持した。Rust 598 件、スキーマ 32 件が合格。

The path node interprets the selected style without accessing the filesystem. Empty strings and embedded NULs are rejected. Long path previews keep 256 Unicode scalar values. The final output retains the full text.

日英での書式変更、無効な入力、取り消しを確認。Offline Chromium passed path, bit set and general browser tests including simulated IME and all examples.

## 11AM　時刻とループの配線 / Timestamps and loop wiring

[例題 timestamp](phase11am.md) の CLI では 1904 年基準の 2082844800 秒と 500000000 ナノ秒を Unix 秒 0 と同じナノ秒に変換し、逆変換で元の値を得た。Rust 606 件、スキーマ 33 件が合格。

ユーザーの希望に沿い、制御構造を枠と端子で直接編集できる操作を優先する。まず本体を開いたときの For と While に対応。次は親グラフ上で内外の配線を一緒に確認できる表示、選択範囲を囲む操作、境界をまたぐ配線を検討する。既存の入出力と繰り返し条件を維持する。

Loop terminals reuse the existing body parameters, output and stop references. The parent still shows a single loop node. The time conversion uses explicit epochs with checked integer seconds.

日英のクリック・ドラッグ配線と取り消しを検証。energy の履歴を [5,11,18,24] から [5,6,7,6] に切り替えて復元した。warmup は停止条件に数値を拒否し、真にすると初回終了で [24,4] を返した。

Offline Chromium passed the loop wiring, nested structure, simulated Case IME, timestamp, path and general browser tests. Native Windows IME remains unverified.

## 11AN　親画面でのループ展開とバイト列 / Inline loops and bytes

[親画面の展開と例題](phase11an.md)。energy の For と warmup の入れ子の While で、親の配線を表示したまま内部の処理を選択できる。開閉・言語変更・実行で保存データと履歴が変わらないことを確認。回数の再配線、展開中の移動量の保存、枠内へのノード追加と取り消しも試験した。枠をまたぐ新規配線から端子を自動生成する機能は未対応。

Rust 616 件、スキーマ 34 件が合格。CLI で [0,255,0] の 3 バイトを復元し、ブラウザーでは空配列と全 256 種類の値も往復できた。

The expanded body uses automatic dependency layout. Parent terminals stay editable. Selecting a child opens focused editing. Changes to a shared definition affect all callers. The editor tests cover inline inspection, byte round trips and exact preservation of binary data.

## 11AO　既存の処理を囲む / Wrap existing operations

[例題と操作手順](phase11ao.md)。wrap_loop は元の 3 から For 3 回と While の両方で 5 になる。日英で 0 回、上限の誤り、取り消しと再実行、保存後の再読込、配線上限超過時の変更防止を Chromium で確認した。状態と外向き出力は各一つの数値に限定。集合は整数と真偽値の一次元配列に対応。Rust 627 件、スキーマ 35 件、集合・バイト列・親画面の展開と全例題のブラウザー試験が合格。

The editor preserves downstream IDs when wrapping supported operations in a For or While loop. The offline tests cover both languages and simulated IME events. Native Windows IME input remains unverified.

## 11AP　範囲選択とエンジンの読み込み / Rectangle selection and engine startup

[操作手順](phase11ap.md)。Shift＋ドラッグで完全に囲んだノードを選択し、While に変換して実行後に取り消せる。Chromium で日英、逆方向、追加選択、縮小、Esc、Delete、配線解除、模擬 IME を確認。Rust 627 件、スキーマ 35 件、ループ化と展開、全例題も合格。Windows 実機の IME は未確認。

Both worker decoding paths returned the same UTF-8 byte count, character count and numeric result. A drag changes only selection until the user explicitly wraps the selected operations.

## 11AQ　ループの固定入力 / Fixed loop inputs

[固定入力の操作](phase11aq.md)。親の出力を展開した枠に接続し、本体の端子と親の配線を同時に追加する。For と While の双方で追加後に保存・再読込し、本体の加算入力をつなぎ替えて 14 と 5 を確認。循環・重複・共有・型不一致の拒否、未解決の配線との ID 衝突回避、取り消しとやり直しを試験。Rust 627 件、スキーマ 35 件、Chromium の固定入力・範囲選択・展開・全例題が合格。IME は模擬試験。

Fixed inputs preserve parent wiring and existing parameter indices. Click and drag wiring both passed in the offline browser. The user still chooses the consuming operation inside the loop.

## 11AR　数値配列から積算ループを作成 / Array sum template

[操作例](phase11ar.md)。CTL-008 のうち単一の数値配列について、要素数を回数に接続し、反復番号で値を取り出して累積する For を作れる。空配列で 0、[2,3,4] で 9。日英、保存再読込、既存配線・未解決参照の維持、取り消しと再実行、誤操作の拒否を確認。Rust 627 件、スキーマ 35 件、Chromium の積算・固定入力・全例題に合格。回数上限の指定と複数配列は未対応。

The template generates ordinary editable nodes. Existing displays remain connected. A new display is a separate action. Browser tests include simulated IME events. Native Windows IME remains unverified.

## 11AS　固定配列の参照 / Indexed fixed inputs

[借用の条件](phase11as.md)。数値配列を For 内で添字参照だけに使うとき、反復ごとの複製と全要素検査を省く。Chromium で 1 から 3000 の合計 4501500 を確認。Rust では履歴、0 回、同じ本体への別入力、複数の添字エラーの診断順、配列全体を消費する場合の容量制限を検証。Rust 634 件、スキーマ 35 件、ブラウザーで積算・固定入力・全例題が合格。

The runtime checks eligible arrays once per For invocation, then borrows them for indexing. Tests with one and four workers verify history, diagnostics and the original allocation limit for other consumers.

## 11AT　配列積算の反復上限 / Bounded array sum

[反復上限の操作](phase11at.md)。配列長と上限から回数を決め、初期値の変更が回数に影響しないようにした。100001 要素の先頭 2 件で 5、空配列や 0 回では初期値を確認。日英の不正値・模擬 IME・選択変更の拒否と保存復元を試験。Rust 634 件、スキーマ 35 件、上限付き・通常の積算と全例題が合格。

The optional limit uses a separate zero lower bound. Tests cover a positive seed, a count of zero, a large source with a small limit, cancellation and undo.

## 11AU　最終値と反復履歴 / Final value and iteration history

[反復履歴の操作](phase11au.md)。メインの数値 For に対して既存の履歴・表示を探し、足りない分だけ追加する。最終値の配線を維持し、3 回で [3,4,5]、0 回で空配列を確認。日英で重複の防止、取り消し、保存再読込、While・真偽値状態・サブグラフ内でのメニュー非表示を検証した。Rust 634 件、スキーマ 35 件、履歴と全例題の Chromium 試験が合格。

A main-graph numeric For loop can expose the updated values alongside its final state. This action reuses existing displays. It does not implement conditional collection or nonnumeric histories.

## 11AV　複数配列の反復回数 / Multiple array lengths

[例題と配線](phase11av.md)。既定では回数上限の適用前に長さの違いを報告し、明示時のみ短い配列に合わせる。積和 200、長さ不一致の拒否、最短 80、空配列、3 入力、取り消し・保存復帰を検証。Rust 638 件、スキーマ 36 件、Chromium の複数配列・テンソル結合・積算・全例題が合格。

The v2 count operation checks all connected numeric arrays before applying a separate limit. The browser tests use both languages and simulated IME. Native Windows IME remains unverified.

## 11AW　2 配列から積和ループを生成 / Dot product template

[操作手順](phase11aw.md)。数値配列を二つ選択し、等長を要求するか短い方に合わせるかを選ぶ。日英で等長 200、異長の拒否、最短 80、空 0、既存配線、取り消しと保存復元を確認。Rust 638 件、スキーマ 36 件、Chromium の積和・複数配列・全例題が合格。

The generated For reads both arrays at the same index. Changes to lengths are checked each time it runs. Existing consumers keep their original inputs.

## 11AX　早期終了と完了回数 / Early exit and completed count

[早期終了の例題](phase11ax.md)。CTL-007 に沿って、明示設定した For が停止を要求した回の値と回数を含めて終了する。最大 5 回で 3 回目に停止し、最終値 5、履歴 [3,4,5] を CLI と Chromium で確認。未指定の For、While、入れ子、0 回、初回停止、共有本体での変更拒否、保存復元、取り消しを試験した。Rust 646 件、スキーマ 37 件、ブラウザーの早期終了・枠配線・履歴・全例題が合格。

The opt-in stop test preserves legacy behavior. The iteration counter works independently of numeric history. An early-exit loop charges history storage as iterations finish. Browser IME events were simulated. Native Windows IME remains unverified.

## 11AY　条件付き収集 / Conditional collection

[例題と操作](phase11ay.md)。CTL-009 の通常数値を対象に、主出力または追加出力を採用条件に従って収集する。全履歴 [3,4,5]、採用値 [4,5]、反復番号 [1,2] が CLI とブラウザーで一致した。全件不採用、0 回、停止した回、複数の収集、入れ子、作業量上限を確認。Rust 654 件、スキーマ 38 件、Chromium の収集・早期終了・全例題が合格。

The collector stores accepted numeric values independently of the full history. Rejected samples still count toward the work budget. Browser tests covered both languages, undo, reload and simulated IME.

## 11AZ　For の右クリック操作 / For context menu

[設定手順](phase11az.md)。早期終了の例で全履歴 [3,4,5] を残し、終了時の値 [5] を別に表示。共有本体の公開範囲を維持し、同じ設定を再利用できる。Rust 654 件、スキーマ 38 件、日英の設定・収集・履歴・全例題のブラウザー試験が合格。

The For menu can add a conditional collector and a display in one undoable operation. Chromium checks included cancellation, simulated IME, reuse and reopening the saved graph.

## 11BA　型付き数値の条件付き収集 / Typed numeric collections

[例題と仕様](phase11ba.md)。整数と f32 の結果型を実行前に確定し、0 回と全件不採用でも保持する。u64 の最大値までの 3 個が CLI とブラウザーで一致した。既存の Plan と Program の構築方法を維持。Rust 660 件、スキーマ 38 件、日英の型付き収集・設定・従来の収集・全例題のブラウザー試験が合格。

The typed plan preserves the sample type for empty collections and avoids converting integers to floating point. Tests covered exact integer limits, mixed collectors, memory accounting and work limits.

## 11BB　真偽値の条件付き収集 / Boolean collection

[例題と仕様](phase11bb.md)。採用した 1、2、3 番目の反復で [false,true,false] を収集。0 件でも 1 次元の真偽値配列を維持する。Rust 663 件、スキーマ 38 件、日英の真偽値・型付き数値・収集設定・既存の収集・全例題のブラウザー試験が合格。

The value and the acceptance flag are independent. The CLI and browser kept false values and their original order. Reusing one signal in both fields only adds one export.

全例題試験の初回に模擬 IME の複合判定が 1 回失敗。原因は未特定。単独での再試験と、失敗時に反復番号・入力欄の接続・別欄の値保持・実行状態・経過時間を出すようにした試験はどちらも合格。日英各 100 回、上限 2 秒の条件は維持した。Windows 実機 IME は未確認。

The first simulated IME run failed a combined assertion. Both isolated reruns passed, including the new diagnostic version. The cause remains unknown. Native Windows IME testing is pending.

## 11BC　親画面でのケース表示 / Inline case preview

[日英の手順](phase11bc.md)。校正の値 10 を表示した状態で、入力「測定開始」の実行結果は 42。ケース切替だけでは保存内容や履歴を変更しない。空キーと既定、合成済み文字と結合文字、101 件の移動、変換取消を確認。Rust 663 件、スキーマ 38 件、ケース表示・キー保持・IME 取消・枠内ループ・全例題の Chromium 試験が合格。実機の Windows IME は未検証。

The selected preview key stays separate from the runtime selector and project data. Browser tests covered Japanese and English, simulated IME cancellation, keyboard navigation and switching pages without splitting a surrogate pair.

## 11BD　順次領域を親画面で展開 / Inline sequence view

[例題と手順](phase11bd.md)。加熱と計測の各段、後始末を直接開ける。模擬加熱の結果は [27.5, 0.5]。同じ定義を 101 回使っても選択した段を編集でき、表示だけでは保存内容を変更しない。Rust 663 件、スキーマ 38 件、順次領域・既存の枠・文字列ケース・全例題の Chromium 試験が合格。

Each step links to its own position even when the same definition appears more than once. Tests covered cleanup, paging, rejected drops, simulated IME, undo and save stability in both languages.

## 11BE　展開した For の出力 / For frame outputs

[日英の手順](phase11be.md)。展開枠の右側で既存の履歴表示を選び、条件を満たす [5] を別に表示した。配線中は両ボタンを無効にして Esc による取消を維持。Rust 663 件、スキーマ 38 件、出力・収集設定・履歴・ループ表示・全例題のブラウザー試験が合格。

The controls follow the context menu's eligibility rules. Tests covered both languages, the While exclusion, simulated IME, canceling a wire, reusing a history display and selecting samples by condition.

## 11BF　停止条件を枠から開く / Loop stop control

[操作例](phase11bf.md)。While と早期終了を使う For は停止条件に、通常の For は早期終了のチェック欄に移動する。停止条件のない For で条件を指定し、5 回から 3 回に変わることと取り消しを確認。Rust 663 件、スキーマ 38 件、停止条件・出力・早期終了・枠内編集・全例題のブラウザー試験が合格。

Both languages were tested for keyboard focus, simulated IME, pending wires, unchanged save data on navigation, editing a previously unset stop condition, undo and redo.

## 11BG　親画面でのループ内定数編集 / Edit numeric constants in place

[手順と型の注意点](phase11bg.md)。しきい値を 4 から 5 に変更すると完了回数は 4、最終値は 6 になった。メイン画面で単独使用の本体だけに鉛筆を表示。Rust 663 件、スキーマ 38 件、数値編集・枠内表示・停止条件・全例題のブラウザー試験が合格。

Browser checks covered Japanese and English, exact u64 storage, out-of-range input, cancellation, simulated IME, undo, reopening files and keeping shared and nested bodies out of the shortcut.

## 11BH　展開時の配線 / Frame-aware data wires

[動作と制約](phase11bh.md)。展開枠の裏に隠れた倍率の線を迂回し、実行結果 42 と保存データを維持した。始点が上側にある場合も端子と照合するよう試験を修正。Rust 663 件、スキーマ 38 件、日英の配線・ケース・順次領域・ループ・デバッグ・全例題のブラウザー試験に合格。

Automatic wires detour around expanded frames. Tests checked the SVG endpoints, four directions, manual waypoints and restoration on collapse.

## 11BI　列挙ケースの展開 / Inline enum cases

[操作例](phase11bi.md)。#2 の名称を計測中から収録中へ変更して並べ替え、英語で再読込しても分岐結果は 42。重複・型違いは未解決にし、既定なしと既定 false を区別。Rust 663 件、スキーマ 38 件、日英の列挙・文字列・IME 取消・配線・全例題のブラウザー試験に合格。

The preview tracks the enum type and permanent item ID. Tests included 101 items, renaming, reordering, an empty arm map, unresolved IDs and preserving the runtime selector.

## 11BJ　ループ境界の直接配線 / Connect through a loop boundary

[手順](phase11bj.md)。親の出力から枠内の空き端子までを一度に接続。内外に同名 ID があっても内部用に別 ID を割り当て、移動・保存後も接続を維持。Rust 663 件とスキーマ 38 件、ブラウザーの直接配線・固定入力・ループ表示・定数・迂回・囲み・全例題が合格。

One undo restores both graphs. Tests exercised click and drag, conflicting IDs, moving a child, For and While, numeric, Boolean and text inputs, simulated IME, Escape, rejected edits and reloading.

## 11BK　端子別の型照合 / Operand types

[対象一覧](phase11bk.md)。枠内への直接配線を 19 演算に拡張。配列と数値を逆順につないでも、要素取得で 19、末尾追加で [7, 19, 1] を確認。Rust 663 件、スキーマ 38 件、端子型・直接配線・固定入力・枠内表示・配列ループ・全例題の試験が合格。

Each input now has its own expected type. Tests checked both wiring orders, an incompatible existing operand, single-input nodes, Undo and reopening saved files.

## 11BL　枠内での直接配線 / Wiring inside loops

[操作手順](phase11bl.md)。親画面のまま単独使用のループ本体のノード間を配線できる。接続先は出力選択中だけ生成する。Rust 663 件、スキーマ 38 件、日英の内部配線・直接配線・停止条件・定数編集・枠内表示・全例題のブラウザー試験が合格。

The browser exercised all supported operand positions, connecting comparisons to Boolean nodes, cancellation, IME handling, cycle checks, undo and save/reload. No new parent inputs are needed for inner wiring.

## 11BM　枠内配線を個別解除 / Disconnect one inner wire

[手順と対象](phase11bm.md)。同じ出力を両方の端子で使っても指定した側だけ解除し、親グラフと残りの線を維持する。Rust 663 件、スキーマ 38 件、日英の個別解除・再接続・手動経路・ループ表示・親からの配線・定数・全例題の試験が合格。

Both context click and Shift+F10 were tested. Undo restores the removed route. Tests covered shared bodies, IME, cancellation, running the reconnected graph and saving it.

## 11BN　枠内のノード追加 / Insert a child node

[操作手順](phase11bn.md)。定数を追加して 2 に編集し、加算への配線を切り替えると、親の配線を維持したまま履歴が [4, 6] になった。Rust 663 件、スキーマ 38 件、日英での追加・編集・接続・解除・固定入力・表示・全例題が合格。

The new control offers 20 choices. Browser tests covered cancellation, IME, shared definitions, undo, saving and running the rewired graph after reloading.

## 11BO　未使用ノードの削除 / Remove disconnected children

[日英の手順](phase11bo.md)。単独使用のループから、参照されていない数値定数と 19 演算を削除できる。確認中にブレークポイントが付いた場合も削除を拒否。Rust 663 件、スキーマ 38 件、枠内の追加・削除・再配線・表示・デバッグ・全例題のブラウザー試験が合格。

Both languages were tested for keyboard and context-menu removal, IME, cancellation and undo. The browser checked all 19 operations, orphaned routes, shared definitions and a breakpoint added after opening the dialog.

## 11BP　枠内の端子へ配線 / Loop terminal wiring

[日英の手順](phase11bp.md)。次回値を反復番号に切り替えて履歴 [0,1,2,3,4] を確認。収集例で次回値を limit にすると全履歴 [4,4]、採用値 [4]、採用番号 [1]。Rust 663 件、スキーマ 38 件、端子・内部配線・停止条件・早期終了・収集・削除・全例題が合格。

Browser tests covered For and While, both languages, named and implicit collections, rejection of incomplete comparisons and duplicate exports, Undo, IME cancellation and reload.

## 11BQ　ビルド条件 / Build conditions

[CTL-012](phase11bq.md) の Rust API を追加。全候補の評価後、一つだけ成立した場合に限りファイルを読み実行する統合試験を追加。エディタ上の領域編集は未対応。
The selector reports all conflicts before loading. The engine test loads only the selected example. No editor support yet.

Rust 672 / schema 38 / Chromium inner_terminal, inner_wire, case_integrity, ime_cancel, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11BR　条件別の検証と実行 / Conditional check and run

[check-region / run-region](phase11br.md) で候補ファイルを開く前に条件を検査。日英の診断末尾は結合文字や改行を復元できる JSON。グラフ内領域の切替は未対応。
Select a whole project before opening it. JSON diagnostics preserve Unicode IDs. In-graph selection is not included.

Rust 678 / schema 38 / Chromium inner_terminal, ime_cancel, utf8, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11BS　状態保持と直前値 / Stateful feedback

[CTL-011](phase11bs.md) を状態操作として追加。日英の結果表と CLI で直前値と更新後の値を区別。並行更新256回と遅延なしの循環拒否を検証。配線図に置くノードは未対応。
Feedback exchanges state under one lock. Checked 256 concurrent updates, rejection of instantaneous cycles and bilingual output. No standalone canvas node.

Rust 685 / schema 38 / Chromium state, inner_terminal, ime_cancel, utf8, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11BT　真偽値定数 / Boolean constants

[For・While の展開枠](phase11bt.md) で真偽値の追加・編集・停止端子への配線と、孤立時の削除に対応。真で1回、偽で For は全回・While は上限エラー。停止端子が使用中の定数を保護。
Add or edit a Boolean inside an unshared top-level loop and wire it to Stop. Verified early exit, While limit, removal guards, undo and save/reload.

Rust 685 / schema 38 / Chromium inner_add, loop_constant, inner_bool, inner_remove, inner_terminal, state, ime_cancel, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11BU　枠内文字列 / Inline text constants

[文字列定数](phase11bu.md) の追加、編集、削除。日英の結合文字、空白、絵文字、改行、IME、保存再読込を検査。CR は JSON 表記で維持。文字数から次回値に接続して実行。
Verified multiline Unicode input, exact CRLF and CR editing, undo, reload and execution with the scalar count as the next loop value.

Rust 685 / schema 38 / Chromium inner_add, inner_remove, loop_constant, inner_bool, inner_text, ime_cancel, utf8, text_edit, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11BV　数値配列 / Numeric arrays

[枠内の一次元数値配列](phase11bv.md) を合計から次回値へ配線。負のゼロ、空配列、不正入力、保存容量超過を検査。変更時は Rust の保存処理で事前確認。
Verified sum to Next, empty arrays, negative zero, invalid entries and a million-element draft exceeding the serialized byte budget. A detached save check protects array edits.

Rust 685 / schema 38 / Chromium inner_array, inner_add, inner_remove, inner_text, inner_bool, loop_constant, ime_cancel, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11BW　ドラッグ配線 / Drag wiring

[枠内の出力から入力と境界端子へ](phase11bw.md) プレビューを表示しながらドラッグ。Esc、枠外、スクロール、フォーカス喪失、IME の取消、型不一致と取り消しを検査。クリック配線も維持。
Drag to empty inputs, Next and Stop with a preview. Verified cancellation, click compatibility, type refusal, execution, undo and redo.

Rust 685 / schema 38 / Chromium inner_drag, inner_wire, inner_terminal, inner_bool, inner_array, ime_cancel, browser / fmt, Clippy 合格・passed. Windows IME・タッチ端末・実機未確認 / no native IME, touch or hardware tests.

## 11BX　ドラッグ時の接続判定 / Drag target hints

[接続候補と拒否理由](phase11bx.md) をプレビューで日英表示。型違い、自己接続、接続済み、入力・次回値・停止条件、取消を検証。保存容量は離した時に検査。
The preview checks only the hovered socket and preserves history. Release repeats validation including the size check.

Rust 685 / schema 38 / Chromium inner_drag, inner_wire, inner_terminal, inner_bool, inner_array, ime_cancel, browser / fmt, Clippy 合格・passed. Windows IME・タッチ端末・実機未確認 / no native IME, touch or hardware tests.

## 11BY　キーボード配線 / Keyboard wiring

[端子にフォーカスした時の説明](phase11by.md) を日英で追加。スクロール時の位置調整、説明と端子の関連、ドラッグ中の Enter 抑止、再描画時の消去を検査。
Focus and hover share connection checks with drag. Verified tooltip association, scrolling, Enter, Escape and redraw cleanup.

Rust 685 / schema 38 / Chromium inner_focus, inner_drag, inner_wire, inner_terminal, inner_bool, ime_cancel, browser / fmt, Clippy 合格・passed. Windows IME・読み上げ実機未確認 / no native IME or screen reader tests.

## 11BZ　選択実行 / Conditional regions

[CTL-003](phase11bz.md) の真偽と文字列に対し、全候補を事前検証し選択した領域だけを実行。未選択のゼロ除算が走らないことを追跡。v2保存、SDK参照追跡、日英ブラウザー例を検証。対応表はこの版では読取専用。
Verified selected-only execution with debug events, exact text keys, fallback, duplicate rejection, SDK dependency handling and v2 round trips. The mapping is read-only in this build.

Rust 694 / schema 40 / Chromium conditional_regions, library_layout, inner_focus, inner_drag, case_integrity, ime_cancel, utf8, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11CA　分岐表の編集 / Branch mapping editor

[既存の真偽・文字列分岐](phase11ca.md) を日英で編集。20件ずつ表示し、全ページの重複、引数、下流の型を検査。確定前の表を保持し、1,021キーで保存再読込と実行を確認。新規作成は未対応。
Validated bilingual editing and undo across 1,021 keys, duplicate navigation, nested drafts and downstream type checks. Creation is pending.

Rust 694 / schema 40 / Chromium branch_editor, branch_pages, conditional_regions, library_layout, inner_focus, inner_drag, case_integrity, ime_cancel, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11CB　分岐先検索 / Branch target search

[プロパティのキー・参照先検索](phase11cb.md) を追加。絞り込み後も ID と版で参照し、既定を残して20件ずつ表示。日英・IME・空白・結合文字・版違い・欠落・重複を検査。
Verified 1,020 keys, search after composition, page selection and unique versioned target resolution.

Rust 694 / schema 40 / Chromium branch_picker, branch_pages, branch_editor, conditional_regions, ime_cancel, case_integrity, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11CC　分岐の新規追加 / Branch creation

[パレットの真偽分岐・文字列分岐](phase11cc.md) から実行可能な例を一括生成。重複追加と取消、既存サブグラフ内での追加、保存容量、検証中の文書切替を確認。
Verified insertion by click and drop, independent references, nested insertion, stale results, save limits, undo and reload.

Rust 694 / schema 40 / Chromium branch_starter, branch_picker, branch_pages, branch_editor, conditional_regions, ime_cancel, inner_drag, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11CD　分岐プレビュー / Branch previews

[親画面で分岐先の配線を表示](phase11cd.md)。表示を切り替えても実行・保存・履歴は不変。直結定数、計算条件、既定、ページ移動、ヘッダーと子からの移動を検証。
Verified bilingual previews, constant and computed selectors, paging and navigation without changing execution or persisted data.

Rust 694 / schema 40 / Chromium inline_branch, branch_starter, branch_picker, inline_loop, branch_editor, ime_cancel, inner_drag, browser / fmt, Clippy 合格・passed. Windows IME・実機未確認 / no native IME or hardware tests.

## 11CE　協調停止 / Cooperative cancellation

CTL-002・SUB-010。While 取消時の後続処理抑止、並列バッチ完了、内側からの後始末と複数エラー保持を検証。ブラウザーの停止操作との接続は次段階。
Verified cancellation at execution boundaries, nested cleanup order and secondary errors. Browser integration follows separately.

fmt, Clippy, Rust 700, schema 40, Chromium 6 suites passed (synthetic IME, no devices).

## 11CF　ブラウザーの停止 / Stop in browser

JSPI 対応ブラウザーの通常実行で後始末を待ち、取消と後始末失敗を表示。再実行、連打、非対応時の即時終了を日英で検証。タイムアウトと強制終了は対象外。
Normal JSPI runs wait for cleanup on Stop. Verified dual diagnostics, repeated Stop, fresh runs and fallback. Forced termination and timeout remain outside the guarantee.

fmt, Clippy, Rust 701, schema 40, Chromium 6 suites passed. Synthetic IME, no physical devices.

## 11CG　依存関係 / Dependencies

IDE-004。メインとサブグラフの直接・間接参照を確認し定義へ移動。循環、欠落、版、ページ送りと履歴不変を日英で確認。
Inspect callers and reachable definitions. Verified cycles, missing targets, versions, keyboard paging and navigation without edits.

fmt, Clippy, Rust 701, schema 40, Chromium 7 suites passed. Synthetic IME, no physical devices.

## 11CH　処理と配置の差分 / Graph and layout changes

IDE-009。diff で旧版と新版のノード ID・版別端子・配置を比較。配置のみの変更、追加削除、重複 ID、UTF-8、原本不変を確認。
Read-only CLI comparison for drafts and saved projects. Verified stable IDs, versioned ports, first and last placements and unchanged input bytes.

fmt, Clippy, Rust 707, schema 40, Chromium 5 suites passed. Synthetic IME, no physical devices.

## 11CI　旧版と比較 / Compare projects

IDE-009。保存前の編集と旧版を比較し、処理、端子、配置を区別。再選択の競合、破損・重複キー、長い ID、ページ送り、Undo を日英で検証。
Compare an earlier file against an unsaved snapshot. Verified worker isolation, stale reads, invalid inputs, long IDs, paging and undo.

fmt, Clippy, Rust 707, schema 40, Chromium 7 suites passed. Synthetic IME, no physical devices.

## 11CJ　3版の競合検出 / Three-way conflict detection

IDE-010。異なる同一項目変更、削除と編集、同一 ID・版の定義衝突を分け、同じ値や独立した変更は除外。座標の整数・小数表記を区別しない。
Read-only conflict report covering concurrent edits, deletions, ambiguous references and per-coordinate layout changes. No automatic merge.

fmt, Clippy, Rust 716, schema 40, Chromium 5 suites passed. Synthetic IME, no physical devices.

## 11CK　ブラウザーでの競合確認 / Browser conflict inspection

IDE-010。手元版・基準版・外部版の比較、破損文書の識別、選択順の変更、参照番号、Undo を日英で確認。自動統合なし。
Verified all three conflict kinds, file-specific decoding diagnostics, selection order, candidate indices and undo. No automatic merge.

fmt, Clippy, Rust 716, schema 40, Chromium 6 suites passed. Synthetic IME, no physical devices.

## 11CL　地域別の日時 / Local timestamp display

TIM-006。表示専用。夏時間終了時のロンドン、東京の翌日、30分時差、ナノ秒、日英と Unicode スカラー位置を確認。地域データはブラウザーに依存。
Verified repeated local times in London, Tokyo midnight, half-hour offsets, nanoseconds and invalid patterns. This uses browser time zone data.

fmt, Clippy, Rust 716, schema 40, Chromium 7 suites passed. Synthetic IME, no physical devices.

## 11CM　入れ子の定数編集 / Nested loop constants

共有のないサブグラフ内で For・While の定数を編集。二重の呼び出し、実行、元に戻す、保存、再読込、共有と循環、適用時の対象変更を確認。
Verified nested edits, run, undo, persistence and rejection of stale scopes, duplicate definitions, shared ancestors and cycles.

fmt, Clippy, Rust 716, schema 40, Chromium 9 suites passed. Synthetic IME, no physical devices.

## 11CN　サブグラフ内の配線 / Nested wiring

共有のない For・While で枠内の追加・切断・再配線・端子変更・削除を検証。共有先へのドロップや固定入力経由の変更も防止。
Verified nested wiring, terminal changes, deletion, seven undo and redo steps and shared-path rejection for fixed inputs and drops.

fmt, Clippy, Rust 716, schema 40, Chromium 15 distinct suites passed, including 13 after the final guard update. Synthetic IME, no physical devices.

## 11CO　数値スライダー / Numeric slider

UI-007。上下限、刻み、小数の中間値、広い範囲での矢印操作、取消・適用・実行・Undo を日英で検証。表示設定は保存対象外。
Verified decimal ties, clamping, keyboard ticks, draft isolation, cancel, run and undo. Slider preferences stay outside the project.

fmt, Clippy, Rust 716, schema 40, Chromium 9 suites passed. Rechecked slider and enum after final changes. Synthetic IME, no physical devices.

## 11CP　回転ダイヤル / Rotary dial

UI-008。359度から1度への回転、上下限、感度、外周とつまみ、上限の連続入力、矢印操作、適用・取消・実行・Undo を確認。
Verified short arcs, clamping, sensitivity, rim and knob dragging, typed limits, keyboard input and draft isolation.

fmt, Clippy, Rust 716, schema 40, Chromium 8 suites passed. Dial suite rerun after final fixes. Synthetic IME, no physical devices.

## 11CQ　ゲージ / Gauge

UI-009。実測値と針を分離。上下限超過、無効範囲、再実行、複数出力・同一 ID の別文書での分離を検証。
Verified actual values, clamped needles, out-of-range notices, invalid bounds, reruns and per-display isolation.

fmt, Clippy, Rust 716, schema 40, Chromium 9 suites passed. Synthetic IME, no physical devices.

## 11CR　表示桁 / Display precision

UI-017。0～15桁の最近接偶数丸め、負のゼロ、最大有限値、出力別の設定保持、桁変更時の実測値と超過判定の不変を確認。
Checked binary64 ties, signed zero, extreme values and independent display preferences. Gauge limits and results use unrounded values.

fmt, Clippy, Rust 716, schema 40, Chromium 8 suites passed. Synthetic IME, no physical devices.

## 11CS　表 / Table view

UI-010。2次元数値・真偽値の表、列ごとの桁数、厳密な整数、空行列、ページ移動、不正な設定時の直前表示保持を確認。
Verified row order, column formats, exact u64 values, empty headers, navigation and retention of the last valid view.

fmt, Clippy, Rust 716, schema 40, Chromium 8 suites passed. Table suite repeated after pagination fixes. Synthetic IME, no physical devices.

## 11CT　XY グラフ / XY plots

UI-015。入力順の描線、標本選択、空列、同値軸、極値、長さ不一致、描画中の軸切替を検証。変位と荷重の模擬サンプルを追加。
Verified acquisition order, sample selection, empty axes, flat and extreme ranges, mismatched lengths and cancellation of incremental plotting. Added a simulated cycle.

fmt, Clippy, Rust 716, schema 40, Chromium 7 suites passed. Synthetic IME, no physical devices.

## 11CU　模擬収録の表示件数 / Live chart history

- [UI-014](phase11cu.md) タスク・チャンネル別に表示点数を設定。各3点表示で全600件のCSVを照合。Chart resizing preserves the full CSV independently of retained points.
- Linux fmt, Clippy, Rust 716, schema 40, offline Chromium 8 passed. 模擬収録のみ。Simulated acquisition only.

## 11CV　RGBA8 画像表示 / RGBA8 image viewer

- [UI-016](phase11cv.md) バイト列と u8 配列を不透明背景に合成。長辺の分割と端の1画素を確認。Straight alpha compositing, scrollable tiles and last-pixel checks.
- Linux fmt, Clippy, Rust 716, schema 40, offline Chromium 7 passed. 分割寸法の最終調整後は画像試験を再実行。Repeated the image suite after final tile sizing.

## 11CW　波形の時刻軸と欠測表示 / Timed waveforms and gaps

- [UI-013](phase11cw.md) 秒単位の時刻軸、欠測と孤立点、100万点とナノ秒差を確認。Decimal timing, gap-aware rendering and keyboard inspection.
- Linux fmt, Clippy, Rust 716, schema 40, offline Chromium 10 passed. 欠測値は描画試験で生成。Nonfinite samples tested in memory only.

## 11CX　単位表示と日本語入力 / Unit labels and IME fixes

- [UI-018](phase11cx.md) 単位表示で数値を維持。変換取消後の下書き消失と列挙名の更新漏れを再現・修正。Display-only units, corrected draft restoration and enum selection refresh.
- Linux fmt, Clippy, Rust 716, schema 40, offline Chromium 10 passed. Chromium CDP と合成イベントで検証。Native Windows IME untested.

## 11CY　プロジェクトの相対パス解決 / Project-relative paths

- [IDE-005](phase11cy.md) CLI と SDK で基準から相対位置を解決。作業ディレクトリ・存在確認に依存せず、権限検査は維持。Lexical resolution only, independent of cwd and file existence.
- Linux fmt, Clippy, Rust 724, schema 40, offline Chromium 4 passed. Windows 向けモジュールの型検査のみ。Windows execution unverified.

## 11CZ　入力範囲と補正通知 / Input bounds and correction notices

- [UI-001, UI-019](phase11cz.md) 型別の閉区間、既定拒否、明示補正と通知、一括確定。Typed validation, atomic updates and opt-in clamping.
- Linux fmt, Clippy, Rust 724, schema 40, offline Chromium 12 passed. f32 の二重丸めを修正し境界6例で Rust の実行結果と照合。Six binary32 boundary cases matched Rust after the rounding fix.

## 11DA　押しボタンと操作ロック / Momentary buttons and input locks

- [UI-002, UI-020](phase11da.md) 真偽値の一時押下、解除、今回だけの実行とロック。One-run Boolean override without saving a transient value.
- Linux fmt, Clippy, Rust 724, schema 40, offline Chromium 9 passed. 配線図の表示追加後に押下試験を再実行。Repeated the hold suite after adding the diagram result notice.

## 11DB　入出力タブ / Front panel tabs

- [UI-011](phase11db.md) 入出力のタブ切替時に未適用の値を保持し、入力エラーを表示。Draft-preserving tabs, keyboard navigation and validation focus.
- Linux fmt, Clippy, Rust 724, schema 40, offline Chromium 9 passed. Linux Chromium のみ。Native Windows IME unverified.

## 11DC　サブグラフの一括開閉 / Collapsible subgraph tree

- [UI-012](phase11dc.md) 展開を保持するグループ、検索と IME 取消の整合、循環拒否。Preserved expansion, composition-aware filtering and validated tree traversal.
- Linux fmt, Clippy, Rust 724, schema 40, offline Chromium 7 passed. IME 修正後はツリーとプロジェクト試験を再実行。Repeated tree and project suites after fixing IME cancellation.

## 11DD　表示名と注釈の検索置換 / Find and replace labels and annotations

- [IDE-008](phase11dd.md) メインと定義の表示名・注釈を言語別に選択。Literal and whitespace-boundary search with explicit per-field selection. The UI covers the open project.
- Linux fmt, Clippy, Rust 724, schema 40, offline Chromium 8 passed. 反復入力の線形探索への修正後に置換試験を再実行。Repeated the replacement suite after fixing repeated-prefix performance.

## 11DE　複数文書の検索と置換コピー / Multi-file search and replacement copies

- [IDE-008](phase11de.md) 開いている文書と追加文書を選択置換し、変更版を別名で保存。Rust validated the downloaded copies. No graph executed.
- Linux fmt, Clippy, Rust 724, schema 40, offline Chromium 8 passed. 保存名衝突の修正後に置換試験2組を再実行。Repeated both replacement suites after reserving the current save name.

## 11DF　別ウィンドウの出力モニター / Detached output monitor

- [UI-022](phase11df.md) 通常実行とデバッグのセッション ID、出力端子別の参照切れ、モニターを閉じても模擬収録が継続。Read-only output window independent of execution.
- Linux fmt, Clippy, Rust 724, schema 40, offline Chromium 10 passed. 重複端子とデバッグ対応後にモニターとデバッグを再検証。Repeated the monitor test and ran the debugger suite after integration.

## 11DG　出力ごとの余白と最小サイズ / Output margins and minimum sizes

- [UI-021](phase11dg.md) 出力別に両端の余白と最小サイズを設定。最小サイズ未満では枠内をスクロール。Per-terminal geometry and local scrolling in the monitor.
- Linux fmt, Clippy, Rust 724, schema 40, offline Chromium 9 passed. 下書き保持の修正後に別画面試験2組を再実行。Repeated both monitor suites after preserving drafts.

## 11DH　対象環境ごとの実行計画 / Target-specific execution plans

- [IDE-003](phase11dh.md) 計算のみと模擬収録ありの対象で対応確認し、検証済みの実行順を再構築。CLI and SDK return unsupported IDs or a new schedule without execution.
- Linux fmt, Clippy, Rust 730, schema 40, offline Chromium 5 passed. 実機アクセスなし。No device access.

## 11DI　対象環境と実行計画の表示 / Target plan viewer

- [IDE-003](phase11di.md) ブラウザーで検証・計画表示のみを実行。古い応答を破棄し、文書の読み替え時は閉じる。Worker-based preview with no acquisition or execution.
- Linux fmt, Clippy, Rust 730, schema 40, offline Chromium 7 passed. 画面幅と文書切替の修正後に表示試験を再実行。Repeated target tests after narrow-window and project-switch fixes.

## 11DJ　欠落したサブグラフの修復 / Repair missing subgraphs

- [IDE-007](phase11dj.md) ID・版・呼出側の端子仕様を照合して必要な定義のみ追加。Whole-document validation precedes a single undoable repair.
- Linux fmt, Clippy, Rust 730, schema 40, offline Chromium 8 passed. 独立した複数の欠落は次段階。Multiple independent missing references still need a joint repair.

## 11DK　複数の欠落参照を一括修復 / Repair multiple missing references

- [IDE-007](phase11dk.md) 独立した複数の参照と共通依存先を一度に復旧。Jointly validate libraries and restore only required definitions in one undoable edit.
- Linux fmt, Clippy, Rust 730, schema 40, offline Chromium 7 passed. 各ライブラリは単体で検証可能なものに対応。Each input library must validate independently.

## 11DL　入力型によるサブグラフ選択 / Select subgraphs by input type

- [SUB-005](phase11dl.md) 完全一致を優先し、無損失変換の候補が複数なら停止。Prefer exact matches and reject ambiguous lossless conversions.
- Linux Rust 738, schema 40, Chromium 6 suites. Windows IME 未確認 / unverified.

## 11DM　配線型から呼び出し先を選択 / Bind calls from wired input types

- [SUB-005](phase11dm.md) 上流から推論し厳密変換を追加、新規保存。Infer types, insert exact casts and validate before writing a new file.
- Linux Rust 744, schema 40, Chromium 6 suites. typed_call 0 → 16. Windows IME 未確認 / unverified.

## 11DN　呼び出し先と変換のプレビュー / Preview call targets and casts

- [SUB-005](phase11dn.md) 適用前の確認と一括取り消し。Preview, apply and undo together. 同一内容の別文書への適用を防止 / discard stale previews on reload.
- Linux Rust 744, schema 40, Chromium 7 suites. Windows IME 未確認 / unverified.

## 11DO　非再入呼び出しの受付と取消 / Queue and cancel non-reentrant calls

- [SUB-007](phase11do.md) ネイティブ受付 API。B を取り消し、A 失敗の後始末後に C を開始。Native queue releases C after failed A cleans up and skips cancelled B.
- Linux Rust 752, schema 40, Chromium 3 suites. Windows 未確認 / unverified.

## 11DP　呼び出しごとに独立したサブグラフ実行 / Isolated subgraph invocations

- [SUB-006・007](phase11dp.md) A の保存後に B が先に終了し各値を保持。B finishes before A resumes, with separate outputs. Native queued invocation uses its reserved version and ticket.
- Linux Rust 760, schema 40, Chromium 3 suites. Windows 未確認 / unverified.

## 11DQ　固定版の動的呼び出し / Checked dynamic invocation

- [SUB-008](phase11dq.md) 純粋計算の登録版と権限、全入出力型を照合。Only authorized pinned packages with a matching signature dispatch.
- Linux Rust 765, schema 40, Chromium 4 suites. Windows 未確認 / unverified.

## 11DR　サブグラフの端子ヘルプ / Subgraph port help

- [SUB-011](phase11dr.md) 実行せず端子・型・必須性・既定値を表示。SDK and CLI describe ports, required inputs and defaults without execution.
- Linux Rust 769, schema 40, Chromium 4 suites. Windows 未確認 / unverified.

## 11DS　呼び出しノードの端子ヘルプ / Port help on call nodes

- [SUB-011](phase11ds.md) 適用前の版を参照し、420万文字のラベルを重複送信せず表示。Preview the selected version without edits, including a 4.2 million character label.
- Linux Rust 769, schema 40, Chromium 5 suites. Windows IME 未確認 / unverified.

## 11DT　呼び出し単位の協調停止 / Cancel a single subgraph invocation

- [SUB-010](phase11dt.md) 二重停止時も子から親の順で後始末を各1回。Repeated stop retains the cancellation and both cleanup failures without publishing outputs.
- Linux Rust 773, schema 40, Chromium 4 suites. Windows 未確認 / unverified.

## 11DU　深さを制限した自己再帰と相互再帰 / Bounded recursion

- [SUB-001・009](phase11du.md) 定義群を一括登録し明示スタックで実行。Atomic registration, shared budget, depth checked before descent. 3! = 6 at depth 4, DEPTH at 3.
- Linux Rust 779 on rerun after concurrent rebuild interrupted CLI tests, schema 40, Chromium 5 suites. Windows 未確認 / unverified.

## 11DV　CLI で階乗と再帰上限を試す / Try recursion limits in the CLI

- [SUB-009](phase11dv.md) run-recursive は再帰定義を個別の JSON から登録。The factorial example returns 6 without executing main.
- Linux Rust 783, schema 40, Chromium 5 suites. Windows 未確認 / unverified.

## 11DW　画面から自己再帰を試す / Try recursion in the editor

- [SUB-009](phase11dw.md) 4つの役割を選んで単独で実行。Run one recursive entry without main or edits. Reject fractional limits before numeric rounding.
- Linux Rust 783, schema 40, Chromium 7 suites. Windows IME 未確認 / unverified.

## 11DX　端子 ID で引数を接続 / Bind arguments by stable port ID

- [SUB-002～004](phase11dx.md) 表示名変更と並び替えで接続を維持。Named bindings preserve false and zero and propagate failed sources.
- Linux Rust 791, schema 40, Chromium 6 suites. Windows IME 未確認 / unverified.

## 11DY　入力端子 ID で配線を移動 / Reconnect by input ID

- [SUB-002](phase11dy.md) 配線と折れ点をまとめて移動して取り消し可能。Preview and validate reordered inputs and move manual wire bends in one undoable change.
- Linux Rust 791, schema 40, Chromium 7 suites. Windows IME 未確認 / unverified.

## 11DZ　位相を維持する周期実行 / Phase-aligned periodic regions

- [CTL-013](phase11dz.md) 超過後は位相を保ち未来の境界へ。Record actual starts and missed deadlines and refuse strict timing guarantees.
- Linux Rust 798, schema 40, Chromium 4 suites. Windows・実機未確認 / Windows and hardware unverified.

## 11EA　サブグラフの周期実行と実測 CSV / Measure periodic subgraph calls

- [CTL-013](phase11ea.md) 版固定、独立した呼び出し、成功時のみ新規 CSV を発行。Pinned calls on a phased schedule, 20 samples measured locally.
- Linux Rust 801, schema 40, Chromium 5 suites. Windows・実機未確認 / Windows and hardware unverified.

## 11EB　周期ログ / Timing CSV

- [TIM-008～010](phase11eb.md) 位相と超過を検証し偏差をグラフ表示。Integer nanosecond measurements, including beyond 2^53, checked against a 20-row local trace.
- Linux Rust 801, schema 40, Chromium 6 suites. Windows・実機未確認 / Windows and hardware unverified.

## 11EC　呼び出し履歴 / Recorded calls

- [DBG-011](phase11ec.md) 開始順を保持し親と非同期起動元を独立して解決。Keep missing links explicit even when later records arrive.
- Linux Rust 808, schema 40, Chromium 5 suites. Windows 未確認 / unverified.

## 11ED　デバッグ実行から履歴を収録 / Record calls during debugging

- [DBG-011](phase11ed.md) 呼び出しとノードの ID を照合。Balanced frame events include failed calls and cleanup. Only explicit run-record-calls executes the project.
- Linux Rust 812 + observer cancellation test, schema 40, Chromium 5 suites. Windows 未確認 / unverified.

## 11EE　デバッグ画面の呼び出し履歴 / Call history in the debugger

- [DBG-011](phase11ee.md) 開始順の履歴、同期親・非同期起動元、終了状態を表示。外部JSONを実行せず読み込み、64ビットIDを保持。ローカルでRust 813件、スキーマ40件、Chromiumの履歴・デバッグ・計時・再配線・IME取消とサンプルを確認。
- Show a debugger snapshot or inspect imported events without execution. Local Chromium checks included Japanese and English history and exact u64 IDs.

## 11EF　デバッグ履歴の保存 / Save debugger events

- [DBG-011](phase11ef.md) ブラウザーの履歴から端子値を含まないJSONを保存。Chromiumで日英の途中・完了記録をダウンロードし、CLIとブラウザーで再読込を確認。Rust 813件、スキーマ40件、既存の履歴・デバッグ・IME取消・サンプルも通過。
- Save call metadata in original order. Verified paused and completed downloads with the CLI and browser.

## 11EG　末尾の固定入力の削除 / Remove trailing fixed inputs

- [ED-002・CTL-010](phase11eg.md) 展開したFor・Whileの未使用入力と経路を一括削除。共有・参照中は保護。日英で実行、Undo/Redo、保存後の表示とボタン上のDeleteキーを確認。
- Verified loop input removal, restoration and protected parent selection in Chromium. Rust 813 and schema 40 passed locally.

## 11EH　ループ内のノード移動 / Move loop nodes

- [ED-003・CTL-010](phase11eh.md) 枠内の移動と位置保存、配線追従、スクロール維持、逆方向配線の外周経路を追加。日英・ズーム・Esc・取り消し・再読込を確認。Rust 813件、スキーマ40件。
- Tested dragging in both loop types, including large diagrams and reversed link routing.

## 11EI　枠内の微調整と自動配置 / Keyboard positioning and automatic layout

- [ED-003・CTL-010](phase11ei.md) Alt＋矢印で移動し、本体の版ごとに自動配置に戻せます。IME・配線中の抑止、スクロール追従、Undo/Redoを日英のChromiumで確認。Rust 813件、スキーマ40件。
- Verified four-direction movement, focus, scrolling, and version-specific reset in the browser.

## 11EJ　ケースの全ページ検索 / Search all case pages

- [CTL-003・004](phase11ej.md) 展開枠から文字列キー・列挙項目を検索。209件での日英ページ送り、変換中クリックの抑止、既定・空・結合文字の区別、実行終了後の再検索を確認。Rust 813件・スキーマ40件。
- Verified indexed navigation, Japanese composition and read-only selection across pages.

## 11EK　ケースの選択行を編集 / Edit the previewed case

- [CTL-003](phase11ek.md) 検索結果から選択した元のキーへ移動。日英で106件の行、CRLFとLF、空キー、既定、IME確定・適用・取り消しを確認。Rust 813件、スキーマ40件。
- Verified editing the exact previewed row without affecting visually similar keys.

## 11EL　文字列ケースのページ編集 / Paged text cases

- [CTL-003](phase11el.md) 201件以上を100件ずつ表示。両画面で203件の日本語入力、未完成JSONの移動、追加削除、重複検出、Deleteキーの保護、取り消しを確認。Rust 813件、スキーマ40件。
- Tested three pages of drafts and whole-table validation in both editors.

## 11EM　言語変更時の下書き保護 / Preserve text case drafts

- [CTL-003](phase11em.md) 両編集画面で4件と203件の下書きが言語切替後も維持されることを確認。変換中のクリック、Deleteキー、他文書との分離、適用とUndoを試験。Rust 813件、スキーマ40件。
- Verified draft preservation across language redraws with simulated IME composition in Chromium.

## 11EN　列挙の下書き保護 / Preserve enum drafts

- [CTL-004](phase11en.md) 項目の並べ替え・翻訳・追加削除、選択ID、分岐値の入力を日英切替でも維持。変換中クリック、行操作後のDelete、適用、Undoを確認。Rust 813件、スキーマ40件。
- Tested bilingual enum drafts, partial JSON, stable IDs and exact original line endings.

## 11EO　循環経路の解析 / Dependency cycle paths

- [ED-008](phase11eo.md) 順序指定を含む閉路を実行せず抽出。Rust 824件、スキーマ40件、Chromiumのケース、ループ、履歴、サンプルを確認。追加で300件を独立計算と照合。
- Shared dependency discovery with validation and tested directed paths, self-edges and deep nonrecursive traversal.

## 11EP　循環経路から接続先を確認 / Go to cycle targets

- [ED-008](phase11ep.md) 版と接続先を照合して対象に移動。101辺のページ送り、参照欠落時の版表示、履歴維持、変更後の誤移動抑止、非実行を確認。Rust 824件、スキーマ40件。
- Tested read-only inspection, target selection across versions and stale-result protection in Chromium.

## 11EQ　既存Forの要素入力 / Indexed For inlet

- [CTL-008](phase11eq.md) 元の回数と配列長で反復を制限し、現在の要素を枠内で配線可能にしました。空、上限0、累積結果、Undo、共有拒否、大きな本体への移動を確認。Rust 824件、スキーマ40件。
- Tested the bounded indexed inlet and live array length with existing frame and array loop tools.

## 11ER　2配列目の要素入力 / Second indexed array

- [CTL-008](phase11er.md) 既定で異長を診断し、明示指定時は最短打切り。上限と先行指定、空、2配列での計算、既存の配線、取消・取り消しを日英で確認。Rust 824件、スキーマ40件。
- Verified strict and shortest modes, live bounds, and preservation of existing count consumers.

## 11ES　全反復の収集 / Collect every iteration

- [CTL-009](phase11es.md) For本体の値を条件指定なしで収集。空、早期終了、停止条件の変更、共有拒否、再利用、取り消し、型付き収集を確認。Rust 824件、スキーマ40件。
- Tested all-iteration collection independently of stop flags, including undo and reuse.

## 11ET　配線の通過数と再生時刻 / Transfer replay schedule

- [DBG-010](phase11et.md) フレームをまたいだ端子別集計と再生時刻を計算。速度133種を独立照合。時刻逆行、精度、欠落、グラフ省略を確認。Rust 836件、スキーマ40件、Chromiumのデバッグと履歴を検証。
- Verified exact nanosecond scaling, incomplete traces and invalid speeds without executing a project.

## 11EU　配線通過の記録 / Record observed input transfers

- [DBG-010](phase11eu.md) 直列デバッグ実行で入力受取を記録。反復、2端子、順序線除外、失敗・上限時の不完全表示、既存保護を確認。Rust 841件、スキーマ40件とブラウザー試験を通過。
- Verified 19 transfers over 11 edges in early_exit and a valid partial prefix after reaching the size cap.

## 11EV　ブラウザーで配線の通過を再生 / Replay transfers offline

- [DBG-010](phase11ev.md) 速度変更、ステップ、一時停止、端子別合計、欠落表示。日英、64ビット値、ページ送り、無効入力、非実行、履歴保持を確認。Rust 841件とスキーマ40件。
- Verified offline browsing, exact frame and timestamp display, and stale data removal.

## 11EW　デバッグした配線をその場で再生 / Replay debugger transfers

- [DBG-010](phase11ew.md) 一時停止中と終了後の転送を保存・再生。長い日本語IDでも上限内で打ち切りを表示。Snapshot observed input deliveries, preserve partial status and reserve space for playback.
- Rust 841, schema 40, offline Chromium JA/EN, CLI replay, large trace and simulated IME passed.

## 11EX　入力端子ごとの通過回数 / Observed transfers per input

- [DBG-010](phase11ex.md) 入力番号・版別に記録を集計し、打ち切り時は下限を表示。Only observed wires are highlighted, including during wiring previews.
- Rust 841, schema 40, offline Chromium JA/EN, repeated slots, version isolation, truncation, fresh runs and simulated IME passed.

## 11EY　利用者・文書別のデバッグ設定検査 / Validate debug settings by user and document

- [DBG-012](phase11ey.md) 独立した設定の形式と両IDを検査。式と参照先の解決はエディター側で行う。Strict UTF-8 sidecar validation including exact 1 MiB round trips.
- Rust 848, schema 40, offline Chromium JA/EN, debug and simulated IME passed.

## 11EZ　停止点とプローブの保存・復元 / Save and restore breakpoints and probes

- [DBG-012](phase11ez.md) 明示的な利用者・文書IDで条件付き停止点とプローブを分離。切替時にデバッグ履歴も消去。Separate manual profiles with atomic validation and missing-target diagnostics.
- Rust 848, schema 40, offline Chromium JA/EN, byte-identical .onm, real conditional pause after restore and simulated IME passed.

## 11FA　プローブで過去の出力を確認 / Inspect earlier probe outputs

- [DBG-009](phase11fa.md) 発火番号別に型と出力のプレビューを参照。未発火と履歴失効を区別。Inspect completed firings without resuming execution.
- Rust 848, schema 40, offline Chromium JA/EN, 400 iterations, byte and count eviction, simulated IME and fresh runs passed.

## 11FB　許容差を使った回帰比較 / Regression comparison with tolerances

- [PERF-008](phase11fb.md) 絶対・相対許容差で基準列と実測列を比較。欠測、極小値、オーバーフローを検証。Core and CLI report failed positions in input order.
- Rust 857, schema 40, offline Chromium JA/EN, debugger and simulated IME passed.

## 11FC　ブラウザーで基準値と実測値を比較 / Compare reference and measured values offline

- [PERF-008](phase11fc.md) JSON・手入力の差分表を100件ずつ表示。相対許容差100%で符号が逆の微小な実測値を見落とす問題も修正。Compare offline without running the project.
- Rust 857, schema 40, offline Chromium JA/EN, pagination, large magnitudes, keyboard and simulated IME passed.

## 11FD　実行結果を回帰比較に取り込む / Compare values from the latest run

- [PERF-008](phase11fd.md) 数値または数値配列を再実行なしで比較欄へコピー。単独で容量を超える出力は入力欄を上書きしない。Copy plain numeric outputs and identify exact source IDs.
- Rust 857, schema 40, offline Chromium JA/EN, early exit, stale results, size boundary and simulated IME passed.

## 11FE　実行ID別の計測・試験集計 / Summarize measurements and tests by run ID

- [PERF-009](phase11fe.md) 有効数、欠測数、平均と試験判定を集計。巨大値の相殺とサンプルの表現範囲を検証。Pool by run, metric and unit without filling missing values.
- Rust 865, schema 40, offline Chromium JA/EN, regression comparison, history and simulated IME passed.

## 11FF　ブラウザーで実行別レポートを表示 / Browse reports by run ID

- [PERF-009](phase11ff.md) 実行別の判定と計測・試験表を表示し、欠測とゼロを区別。Independent pagination, exact IDs and stale response protection.
- Rust 865, schema 40, offline Chromium JA/EN, invalid data, narrow layouts and simulated IME passed.

## 11FG　直前の実行時間を確認・保存 / Inspect and save the latest run timings

- [PERF-009](phase11fg.md) 通常実行とデバッグの時間を経路別に表示。経路名の重複は記録順で区別。Export recorded timing data without node values or labels.
- Rust 865, schema 40, offline Chromium JA/EN, CLI round trip, path collisions, no rerun and simulated IME passed.

## 11FH　Forの枠に配線して反復結果を収集 / Collect loop values by wiring to the For border

- [CTL-009](phase11fh.md) 内部の数値出力を「収集」へ配線し、全反復または条件付きで配列化。Drag or click to preselect the collector source.
- Rust 865, schema 40, offline Chromium JA/EN, real pointer drag, early exit, undo/redo, shared body guards and simulated IME passed.

## 11FI　For・Whileの枠内で停止点とプローブを設定 / Debug inside expanded For and While loops

- [DBG-004・009](phase11fi.md) 枠内の停止点・プローブを切り替え、単独所有時は親画面のまま一時停止。Shared bodies show settings without a misleading caller-specific position.
- Rust 865, schema 40, offline Chromium JA/EN, repeated pause, watch navigation, shared calls, IME simulation and wiring guards passed.

## 11FJ　ループ内の配線に通過回数を表示 / Show transfer counts inside expanded loops

- [DBG-010](phase11fj.md) 受信ノードに端子別の観測回数を表示。共有と順序線は除外。Show only observed deliveries on expanded loop wires.
- Rust 865, schema 40, offline Chromium JA/EN, repeated slots, graph versions, shared bodies, reset, truncation and simulated IME passed.

## 11FK　ループ内の右クリックでデバッグ / Debug loop nodes from the context menu

- [DBG-004・009](phase11fk.md) For・While 枠内で停止点・プローブと履歴を扱う。配線解除後のフォーカスを復元。Toggle breakpoints and probes, inspect history and keep focus after disconnect.
- Rust 865, schema 40, offline Chromium JA/EN, inner menu, debug, counts, wiring, removal and simulated IME passed.

## 11FL　抜ける呼び出しを履歴から選択 / Step out of a selected call

- [DBG-008](phase11fl.md) 一時停止時に現在の呼び出しと親を選択。古い履歴と外部ファイルからの再開を防止。Only the current, untruncated synchronous chain can resume execution.
- Rust 865, schema 40, Chromium JA/EN, simulated IME, history, live debugger and the returned-value example (3 → 6 before addition) passed.

## 11FM　配線画面の右クリックパレット / Find functions and structures on the diagram

- [ED-001・011](phase11fm.md) 空白を右クリックして分類・名称・機能 ID から検索。日本語変換中の誤配置と候補選択中の背面削除を防止。Search the existing catalog and insert at the original click position.
- Rust 865, schema 40, Chromium JA/EN, zoomed placement, undo, workbench, annotations, simulated IME and debugger regressions passed.

## 11FN　操作パネルで制御器と表示器を追加 / Add controls and indicators on the front panel

- [UI-001〜021・ED-001](phase11fn.md) 空白の右クリックで制御器7種と表示器を追加。パネル内は自動整列。Place terminals in free diagram space and reveal the relevant panel tab.
- Rust 865, schema 40, offline Chromium JA/EN, all 28 pairs of eight new terminals, drafts, undo, tabs, mirror, workbench and simulated IME passed.

## 11FO　操作パネルと配線図の端子を相互に移動 / Navigate between front panel items and diagram terminals

- [UI-001〜021・ED-011](phase11fo.md) 同じ表示名でも端子 ID で対応付け。不正な入力があれば移動前に元の欄に戻す。Navigate by main-terminal identity and reveal the matching tab.
- Rust 865, schema 40, offline Chromium JA/EN, duplicate IDs, subgraph scope, drafts, undo, tabs, mirror, palettes and simulated IME passed.

## 11FP　通常のデータ配線を直角に表示 / Use right angles for automatic data wires

- [ED-004〜007・018](phase11fp.md) 通常の自動配線を水平・垂直に描画。逆方向は端点の上下の空きを使う。Manual waypoints and expanded-frame detours keep their existing rules.
- Rust 865, schema 40, Chromium JA/EN, reverse and narrow paths, pin geometry, zoom, undo, saved bytes, execution, frame detours, counts and simulated IME passed.

## 11FQ　配線と端子から型を読む / Read types from wires and terminals

- [ED-004〜007](phase11fq.md) 数値・真偽値・文字列・配列を表示し、重複 ID で自動配置が停止しない不具合を修正。Type-aware colors, shapes and widths preserve live debugger highlighting.
- Rust 865, schema 40, Chromium JA/EN, duplicate ID redraw, typed wires, array widths, overlays, tensor and numeric operations, case integrity and simulated IME passed.

## 11FR　自動配線の分岐点と交差を区別 / Distinguish wire junctions from crossings

- [ED-004〜007](phase11fr.md) 共通の出力から分かれる位置だけに丸印を表示。Mark only splits along a shared path without treating a crossing as a connection.
- Rust 865, schema 40, Chromium JA/EN, multi-stage splits, independent crossings, saved bytes, undo, manual routes, type and debug overlays, simulated IME passed.

## 11FS　循環経路を配線図で確認 / Highlight detected cycles on the diagram

- [ED-007・008](phase11fs.md) 循環検査の経路を端子番号とグラフの版に合わせて強調。Show the reported data and ordering edges and clear stale marks on edit.
- Rust 865, schema 40, Chromium JA/EN, cycle inspection, reverse order geometry, repeated slots, undo/redo, wire counts, debug overlays and simulated IME passed.

## 11FT　見つからない接続元を入力端子に表示 / Mark missing sources at the affected inputs

- [ED-007](phase11ft.md) 現在のグラフにない接続元を破線と × で表示。Preserve the unresolved ID until the user reconnects or disconnects it.
- Rust 865, schema 40, Chromium JA/EN, cross-graph IDs, empty slots, reconnect, undo, redo, zoom, cycle and type overlays and simulated IME passed.

## 11FU　重なる縦配線を接続元ごとに分離 / Separate overlapping vertical wire runs

- [ED-004〜007](phase11fu.md) 前向きの自動配線が縦方向に重なった場合に間隔を確保。Keep each producer's branches together and preserve manual geometry.
- Rust 865, schema 40, Chromium JA/EN, shared and independent runs, frames, manual routes, zoom, execution, cycle, missing sources and simulated IME passed.

## 11FV　配線の右クリックでプローブと停止点を設定 / Set probes and breakpoints directly on wires

- [DBG-004・009](phase11fv.md) 分岐元を共通化し、交差では対象を明示選択。Right-click automatic or manual wires to inspect sources without choosing an arbitrary producer.
- Rust 865, schema 40, Chromium JA/EN, wire hit testing, crossing selection, F9, shared branches, zoom, workbench, debugger, routes and simulated IME passed.

## 11FW　算術演算の型エラーを入力ごとに表示 / Identify incompatible arithmetic inputs during validation

- [ED-007](phase11fw.md) Rust の検証器が特定した加減乗算の入力番号とグラフの版を図上で照合。Highlight non-numeric operands individually or both sides of a failed promotion without parsing error text.
- Rust 866, schema 40, Chromium JA/EN, one and two invalid operands, mixed integers, graph versions, edits, rerun, undo, wire overlays and simulated IME passed.

## 11FX　配線図と操作パネルを並べて表示 / View the diagram and front panel side by side

- [UI-022・シナリオ12](phase11fx.md) 1文書の配線と入力を同じ画面で確認。下書き中は図をロックし、誤削除と未完了の配線持越しを防止。Preserve graph scope and zoom while switching layouts.
- Rust 866, schema 40, Chromium JA/EN, 500–1680px, edit, run, undo, IME, validation, focus, panel and diagram palettes, debugger regressions passed. Human evaluation pending.

## 11FY　並べて表示したまま端子と部品を往復 / Locate terminals and controls without leaving the paired view

- [UI-022・ED-011](phase11fy.md) メインの端子・制御器・表示器の対応を左右表示のまま確認。Switch tabs, validate drafts and locate the correct terminal on Main without hiding either view.
- Rust 866, schema 40, Chromium JA/EN, paired and standalone navigation, draft validation, undo, same-ID scopes, palettes and simulated IME passed.

## 11FZ　空の文書から加算・分岐・型エラー修正を確認 / Addition, fan-out and type repair

- [移行シナリオ12の手順2](phase11fz.md) 日英の操作記録と文書を保存。Build via UI, diagnose and repair input 2, run, save, reopen in the opposite language and confirm both outputs equal 42.
- Rust 866, schema 40, offline Chromium JA/EN, simulated IME and paired view regressions passed. Experienced-user evaluation pending.

## 11GA　Forで囲むときに反復回数を直接指定 / Enter an iteration count when wrapping a For loop

- [CTL-001・移行シナリオ12](phase11ga.md) 回数を直接入力して親に定数を配置し、一度のUndoで戻す。Preserve existing count selection and avoid reserved IDs.
- Rust 866, schema 40, Chromium JA/EN, full-width counts, bounds, simulated IME, undo, save/reload and final 5 with history [3, 4, 5] passed.

## 11GB　サブグラフから元の呼び出し位置に戻る / Return from a subgraph to its exact call site

- [SUB-001〜004](phase11gb.md) 3通りの入口から定義に進み、元の呼び出しを選択して表示位置を復元。Nested navigation retains caller identity and version.
- Rust 866, schema 40, Chromium JA/EN, duplicate and ambiguous IDs, nesting, camera restoration, simulated IME, extraction and loop regressions passed. The duplicate-ID test targets the visible top card.

## 11GC　呼び出し側で必須入力と既定値を確認 / Inspect required and defaulted subgraph ports

- [SUB-003・011](phase11gc.md) 未接続の必須端子を強調し、本体・端子の右クリックで該当版の端子ヘルプを開く。Call pins expose IDs, names and defaults with version-specific help.
- Rust 866, schema 40, offline Chromium JA/EN, call return, port rewiring, extraction, split view, wire diagnostics and simulated IME passed.

## 11GD　展開ループの四隅 / Expanded loop corners

- [CTL-001・002](phase11gd.md) 左上の For 回数、左下の反復番号、右下の While 停止条件を配置。反復番号での Delete が親の選択を消す問題も修正。The count wire and stop target follow their controls. Iteration navigation preserves the parent graph.
- Rust 866, schema 40, offline Chromium JA/EN, dense scrolling, keyboard, wiring, execution, save stability and simulated IME passed.

## 11GE　反復間の値と配列要素 / State transfers and indexed elements

- [CTL-001・002・007〜011](phase11ge.md) 前回値と次回値を対で示し、反復番号による配列参照を識別。Direct array reads by iteration index are distinguished from fixed indices and whole-array use.
- Rust 866, schema 40, offline Chromium JA/EN, indexed and paired arrays, saves, For/While execution, simulated IME and all examples passed.

## 11GF　操作パネルの自由配置 / Place controls directly on the front panel

- [UI-022・ED-001](phase11gf.md) 右クリック位置へ制御器と表示器を配置し、安定 ID に対応する座標を保存。実行後もスクロール位置を維持。A new empty panel uses a 16 px grid. Older populated graphs retain their automatic layout.
- Rust 866, schema 40, offline Chromium JA/EN, migration workflow, panel, paired view, invalid metadata, undo/redo, IME simulation and examples passed.

## 11GG　操作パネルの部品を移動 / Move front panel cards

- [UI-022・ED-001](phase11gg.md) 取っ手のドラッグと矢印キーで移動し、重なる移動を防止。移動後の下書きと実行結果を維持。Drag previews, Escape and keyboard steps share collision checks. Other automatic cards keep their positions.
- Rust 866, schema 40, offline Chromium JA/EN, drag, keyboard, blocked moves, IME simulation, worker guards, undo, save and reload passed.

## 11GH　操作パネルの作業位置 / Front panel viewport

- [UI-022・シナリオ12](phase11gh.md) 単独と並べて表示でスクロール位置を別々に復元し、文書をまたいで引き継がない。Restore both axes across diagram, tab and language switches. Keep displaced neighbors stable in overlapping drafts.
- Rust 866, schema 40, offline Chromium JA/EN, view transitions, same-name file isolation, undo/redo preservation, IME simulation and all examples passed.

## 11GI　For と反復履歴の同時作成 / Wrap a For with iteration history

- [CTL-001・002、シナリオ12.3](phase11gi.md) 反復履歴を作成時に選択可能。While の上限に全角数字を受理。Recorded the blank-canvas For and While gestures and bilingual diagram captures.
- Rust 866, schema 40, offline Chromium JA/EN, history 0/3 passes, first-pass stop, node/link limits, undo/redo, save and simulated IME passed.

## 11GJ　展開ループへの復帰 / Restore expanded loop context

- [CTL-001・002](phase11gj.md) 内部定義からループ枠に戻ると展開状態、倍率、位置、内部スクロール、選択を復元。Return from the iteration shortcut, body nodes or stop control to the exact loop version.
- Rust 866, schema 40, offline Chromium JA/EN, 12 loop return paths, calls, nested frames, structure workflow, save and simulated IME passed.

## 11GK　ケース検索と配線済みの例 / Search for a wired text branch

- [CTL-003・シナリオ12.3](phase11gk.md) 日英の検索語で通常のケースと配線済みの文字列分岐を表示。Show the wired key's role and test preview versus execution.
- Rust 866, schema 40, offline Chromium JA/EN, CDP composition, start/stop switching, case editing, paging and UTF-8 reload passed.

## 11GL　登録済みのキーを選ぶ / Pick registered keys

- [CTL-003・UI-005](phase11gl.md) 文字列制御器から接続先のケースキーを検索し、適用前の下書きに設定する。Preserve exact strings and line endings when choosing a key.
- Rust 866, schema 40, offline Chromium JA/EN, direct and shared selectors, CR/LF/CRLF, Unicode, IME simulation, drafts, undo, redo and execution passed.

## 11GM　サブグラフの作成とデバッグ / Subgraph extraction and debugging

- [SUB-003・DBG-004〜011、シナリオ12.4](phase11gm.md) 端子とウォッチの表示番号を統一。条件式の番号を別途明示。Verified the 40-to-42 probe workflow with separate stops in the caller and body.
- Rust 866, schema 40, offline Chromium JA/EN, call workflow, port help, history, breakpoints, wire probes and simulated IME passed.

## 11GN　ケース編集から元の行に戻る / Return to the edited case row

- [CTL-003・シナリオ11](phase11gn.md) キーの改名と前の行の削除をまたいで同じ行を表示し、元の位置・倍率を復元。Follow the exact row through rename, deletion, Apply or Back without normalizing keys.
- Rust 866, schema 40, offline Chromium JA/EN, 200 and 203 rows, CRLF, CDP composition, duplicates, scroll, undo and all examples passed.

## 11GO　展開枠の直角配線 / Orthogonal frame connections

- [ED-004〜007・018](phase11go.md) 展開した外枠の直接の入出力も直角主体で描き、分岐点を表示。Preserve explicit routes while rendering frame pins as automatic orthogonal paths.
- Rust 866, schema 40, offline Chromium JA/EN, For/While, Case, two branch types, sequence, reverse routing, zoom, save and simulated IME passed.

## 11GP　展開枠の迂回と分岐点 / Route around expanded frames

- [ED-004〜007・018](phase11gp.md) 分離後の直角配線で枠との交差を判定し、迂回後に分岐点を計算。Check actual geometry after lane separation and preserve unrelated junctions.
- Rust 866, schema 40, offline Chromium JA/EN, frame clearance, lane separation, manual routes, branch markers, execution, save and simulated IME passed.

## 11GQ　内部配線と分岐点 / Inner wiring and junctions

- [ED-004〜007・018](phase11gq.md) For・While・真偽分岐・文字列分岐の中で、データ線を直角で結び、分岐点を表示。手動の列交換時は他のカードの裏を通る場合あり。
- Orthogonal inner data wires and junctions exclude order-only edges. Rust 866, schema 40 and 15 offline Chromium suites passed, including JA/EN, simulated IME, execution and save checks.

## 11GR　手動配置後の内部配線 / Wiring after manual moves

- [ED-004〜007・018](phase11gr.md) 手動配置したループ内のデータ線をノードの外側に迂回。分岐位置の探索から再帰を除き、1,024 ノードの For で計算結果 8 と分岐点 1 個を検証。
- A bounded pass routes around loop nodes. Iterative junction detection handles long shared paths. Rust 866, schema 40 and 15 offline Chromium suites passed, including JA/EN and simulated IME.

## 11GS　実行操作の共通配置 / Shared execution controls

- [UI-022・DBG-001〜003](phase11gs.md) 操作パネル・配線図・並列表示に共通の実行ボタン群を左上に配置。通常の停止、デバッグ中の停止・一時停止・続行、IME 変換中の保護を確認。
- Run and dedicated Stop plus debug Pause and Continue in the shared header. Rust 866, schema 40 and 14 offline Chromium suites passed in JA/EN with simulated IME.

## 11GT　通常実行の一時停止と続行 / Pause and resume an ordinary run

- [DBG-001〜003](phase11gt.md) JSPI 対応の単一ワーカーで確認点を待って一時停止。同一実行の続行・使用済み番号の拒否・取消時の後始末、操作パネルと出力モニターの状態を確認。収録・外部時計・機器・複数枝の一斉停止は対象外。
- Rust 866, schema 40 and 15 offline Chromium suites passed in JA/EN with simulated IME. A separate 16-second hold preserved the remaining timeout and allowed cancellation.

## 11GU　順次領域への復帰 / Return to a sequence occurrence

- [CTL-005](phase11gu.md) 同一定義を繰り返し使う場合も、親の表示位置・手順のページ・横スクロール・フォーカスを復元。後始末、タブ切替、ページをまたぐ移動、取消を確認。
- Rust 866, schema 40 and 13 offline Chromium suites passed including the corrected fixture with an explicit empty layout, JA/EN, simulated IME and saved byte comparison.

## 11GV　ループ枠への直接配置 / Palette drops inside loops

- [CTL-001・002、ED-001](phase11gv.md) For・While の枠内へドラッグで配置。パレットからのドラッグ開始で内部スクロールがリセットされる問題を修正。外側と内側の配線中、IME 変換中、共有本体は変更しない。
- Rust 866, schema 40 and 17 offline Chromium suites passed, including real palette drag at reduced zoom, vertical scroll, undo/redo and simulated IME in JA/EN.

## 11GW　順次領域の内部配線 / Inspect sequence wiring

- [CTL-005](phase11gw.md) 手順と後始末を1区画ずつ親画面で確認。内部のノード選択、定義からの復帰、重複する手順と版、日英の3段表示を確認。枠内での直接編集は未対応。
- Rust 866, schema 40 and 15 offline Chromium suites passed including JA/EN, simulated IME, execution and save checks.

## 11GX　枠内データ線の型 / Wire types inside structures

- [ED-004〜007](phase11gx.md) ループ、分岐、順次領域の内部配線・分岐点・ループ出力端子を型で色分け。親の同名ノードとは別に判定し、配列は太線、説明は日英対応。
- Rust 866, schema 40 and 17 offline Chromium suites passed. CSS, type labels, arm selection, run results and simulated IME were checked in JA/EN.

## 11GY　分岐先からの復帰 / Return from a branch definition

- [CTL-003・004](phase11gy.md) 選択キーと実行入力を分離したまま、真偽・文字列の分岐から元の位置へ戻る。日本語・既定・同名キー、共有先の版、スクロール、倍率、フォーカスを確認。
- Rust 866, schema 40 and 17 offline Chromium suites passed including JA/EN, simulated IME, exact key, execution and save checks.

## 11GZ　分岐内の定数編集 / Edit constants in a branch

- [CTL-003・004](phase11gz.md) 表示中の分岐の定数を編集。専有する定義と参照経路だけを対象にし、適用時も確認。保存・停止・エラー後のボタン復帰を検証。
- Rust 866, schema 40 and 20 offline Chromium suites passed. Tests include JA/EN, simulated IME, shared callers, undo, UTF-8 save and reload, plus runtime selection.

## 11HA　ブラウザー版のビルドと試験 / Shared offline editor path

- [既定の出力先](phase11ha.md)をビルドと199本の試験で共通化した。日英の README 冒頭に製品・設計・安全と起動手順をまとめ、安全上の懸念を再確認する試験例を追記した。
- Rust 866件、スキーマ40件、オフライン Chromium 200本（独立したタイミング表示の1本を含む）が合格。別名で生成した HTML のバイト一致、モジュール呼出しと作業フォルダーを変えた直接実行も確認した。Windows の実 IME と実機は未評価。
- The build and editor tests share one path. All 200 browser scripts passed, including simulated Japanese composition and a separate timing viewer.

## 11HB　順次領域の手順と後始末で定数を編集 / Edit step and cleanup constants

- [配線表示の鉛筆](phase11hb.md)から、ほかの操作と共有していない定義の定数を編集できる。適用する直前にも対象の手順と版、共有状態を照合する。
- Rust 866件、スキーマ40件、オフライン Chromium 13本が合格。日英で手順2変更後の結果24、後始末のみ変更後の結果20、模擬IME、無効値、保存、取消・やり直し、同名の別版を確認。
- Edit an unshared sequence constant in place. Tests cover output, shared definitions, stale dialogs and focus after applying.

## 11HC　枠内の循環経路 / Cycle paths inside expanded structures

- [循環経路の表示](phase11hc.md)をループ・真偽分岐・文字列分岐・順次領域に拡張。検査が返した定義、版、接続元、接続先、種類と番号を照合し、該当する線だけを示す。
- Rust 866件、スキーマ40件、オフライン Chromium 12本が合格。入力2本と先行2本の区別、自己依存、同名別版、日英の説明、スクロール、編集と取消を確認。
- Exact reported cycle edges are marked in expanded diagrams. The data type and cycle description share one tooltip.

## 11HD　枠内の演算の型エラー / Arithmetic errors in expanded diagrams

- [検証結果に対応する配線](phase11hd.md)を枠内でも強調。数値以外の入力と、共通型がない数値同士を区別し、元の型とエラーを一緒に表示する。
- Rust 866件、スキーマ40件、オフライン Chromium 11本が合格。日英と5構造で実際の検証、スクロール、親や別版・順序線の除外、修正後の再検証を確認。
- Show only the exact inputs returned by the Rust arithmetic validator, preserving the viewport through validation.

## 11HE　枠内の不明な接続元 / Missing sources in expanded diagrams

- [接続元が不明な入力](phase11he.md)を短い赤い破線で示し、ノードの読み上げ用ラベルにも入力番号と元の ID を追加。空欄と先行条件を区別する。
- Rust 866件、スキーマ40件、オフライン Chromium 12本が合格。日英で5構造の表示、同名の親・別版、修正と取消、表示だけでは文書や履歴を変更しないことを確認。
- Missing input stubs use the displayed definition only and do not create dataflow edges.

## 11HF　不明なループ入力の解除 / Repair unresolved inputs in loops

- [ループ内の右クリックと Shift+F10](phase11hf.md)で、接続元が欠落していても該当する入力だけを解除できる。デバッグ表示でも停止後に使える。
- Rust 866件、スキーマ40件、オフライン Chromium 13本が合格。日英、模擬IME、経路と履歴、残る端子の維持、操作中の参照の復活・差替え・共有化の拒否を確認。
- An unresolved input is removable by its exact slot and saved ID. The dialog will not disconnect a replacement wire.

## 11HG　分岐と順次領域のデバッグ / Debug branches and sequences

- [停止点とプローブ](phase11hg.md)を枠内の F9・Shift+F9 とデバッグメニューから設定できる。別の呼出箇所と共有する定義では現在位置と直近値を枠内表示しない。
- Rust 866件、スキーマ40件、オフライン Chromium 15本が合格。日英の分岐・手順・後始末の設定、模擬IME、真偽分岐の停止と履歴、共有定義と別版の区別を確認。
- Debug in the displayed region using its exact definition version. Shared definitions retain common settings and history.

## 11HH　枠内配線の通過回数 / Transfers in expanded structures

- [通過した入力線と回数](phase11hh.md)を真偽・文字列分岐、順次手順と後始末の表示でも確認できる。ループの観測色が型色で隠れる問題を修正した。
- Rust 866件、スキーマ40件、オフライン Chromium 14本が合格。日英のデバッグ実行で通過色、別版、同一入力2本、切替、共有定義除外、再実行と保存内容不変を確認。
- Transfer counts stay scoped to unshared definitions and exact input slots, including cleanup.

## 11HI　枠内配線を右クリックしてデバッグ / Debug from an inner wire

- [内部配線の接続元](phase11hi.md)に右クリックで停止点とプローブを設定。設定先の定義と版を表示し、操作時に配線と対象の一致を確認する。
- Rust 866件、スキーマ40件、オフライン Chromium 14本が合格。日英・5構造で実座標の右クリック、縮小、別版、模擬IME、順序線と未解決参照の除外、古いボタンの無効化を確認。
- Region wire menus retain exact graph scope and source identity across branch or step selection.

## 11HJ　日本語ケースの実行先を照合 / Verify Japanese case execution

- [試験用の既定先](phase11hj.md)を「停止」と同じ数値を返す別版に分け、呼び出し履歴で「測定開始」「停止」「停止中」を区別した。製品のサンプルと実行仕様は変更していない。
- Rust 866件、スキーマ40件、オフライン Chromium 14本が合格。模擬IME、列挙ID 2と0、取消・再適用、別言語で保存内容と配線を確認した。Windows実IMEは未評価。
- Checked the exact called definition for equal-output alternatives and the identity of renamed enum items across both language directions.

## 11HK　日本語入力直後の無応答を監視 / Out-of-process response check

- [別プロセスの監視](phase11hk.md)で日英と文字列・列挙の4通りを各100回、取消・確定・別欄への移動の計1,200操作で検査した。
- Rust 866件、スキーマ40件、オフライン Chromium 11本が合格。今回の Linux 環境での最長応答は281.0 ms。独立した無応答の模擬試験でも2秒の期限で失敗を検出。実Windows IMEは未評価。
- The watchdog runs independently of the renderer. These timings include host scheduling and reflect one Chromium simulation only.

## 11HL　日本語 IME 手動確認画面 / Manual Japanese IME checker

- [専用HTML](phase11hl.md)で、固定した模擬データの文字列と列挙項目を日英で確認できる。候補クリック、Enter、Esc、変換中の移動を選んで、一致・不一致を画面内で集計する。
- Rust 866件、スキーマ40件、オフライン Chromium 11本が合格。誤確定を含む模擬入力で画面と判定を検証。クラウドの管理設定で file URL の直接起動はできず、生成HTMLをメモリーで検査した。Windows実IMEは未評価。
- A separate offline page guides manual IME checks with bundled data only. Synthetic input validates the checker, not the native candidate window.

## 11HM　日本語入力の不一致の理由 / Manual IME diagnostics

- [専用画面](phase11hm.md)で開始ボタンからの F5・Delete 等の誤発火を抑止。通知と最終値を別々に照合し、遅延・重複を含む不一致の理由と定型イベントの順序を表示する。
- Rust 866件、スキーマ40件、オフライン Chromium 8本が合格。遅延・重複・終了欠落、誤確定後の手修正、編集・実行の誤発火、ブラウザー保存領域へのアクセス0件を確認。Windows 実 IME は未評価。
- The checker handles delayed end events, rejects corrected mismatches and blocks editor shortcuts. The normal editor has no changes to shortcut behavior.

## 11HN　パレットで For・While の枠を描く / Draw loops from the palette

- [右クリックのパレットから範囲を描く](phase11hn.md)操作を追加。完全に囲んだノードだけを候補とし、作成まで元の選択と履歴を保つ。日英の画面と練習用ファイルも収録。
- Rust 866件、スキーマ40件、オフライン Chromium 13本が合格。日英で両方向からのドラッグ、取消、Undo、履歴 [3, 4, 5]、While 停止値5を確認。保存した For の例も CLI で実行した。
- Draw a rectangle from empty diagram space. Only fully enclosed nodes are wrapped in one undo step.

## 11HO　分岐・手順・後始末の枠内配線 / Rewire branch and sequence bodies

- [練習例と操作手順](phase11ho.md)。単独使用の定義だけ、右クリックや Shift+F10 で入力を外し、クリックかドラッグでつなぎ直せる。表示中の版と接続先を検証し、枠内で再接続できない型は事前に知らせる。
- 接続直後の Delete で親が消える問題を再現して修正。最終ビルドで Rust 866件、スキーマ40件とオフライン Chromium 7本に合格。日英で実行先、共有、変換中、表示切替、保存と履歴を確認。文字列分岐の練習例は CLI で初期値 12 を確認。
- Reconnect an input without leaving the parent. Focus returns to the child so Delete cannot remove the selected parent.

## 11HP　枠内でノードを追加・削除 / Add and remove nodes in private regions

- [「停止」の計算を変える](phase11hp.md)。分岐・手順・後始末で定数や基本演算を追加し、未使用なら確認して削除できる。共有定義、使用中のノード、表示切替前の対象を保護する。
- Rust 866件、スキーマ40件、オフライン Chromium 17本に合格。日英の文字列分岐・手順の保存結果がそれぞれ一致し、再読込と CLI で 19 を確認した。
- The bilingual exercise changes the selected Japanese branch from 12 to 19 and verifies the same target after key sorting.

## 11HQ　分岐・手順・後始末の枠内配置 / Reposition nodes in private regions

- [ドラッグと Alt＋矢印](phase11hq.md)で枠内の座標を変更できる。自動配置は表示中の定義だけを対象とし、他の版や内部編集画面の座標を保つ。移動後の Delete を親に渡さない。
- Rust 866件、スキーマ40件、オフライン Chromium 17本に合格。日英でドラッグの取消・履歴・再読込・共有を確認。分岐と手順の例はそれぞれ日英の保存結果が一致し、CLI で 12 と 11 を返した。
- Move and reset a single region's compact positions without affecting execution or the separate body canvas.

## 11HR　パレットから枠内へドラッグ / Drop nodes into private regions

- [分岐・手順・後始末への追加](phase11hr.md)。表示中の版だけに定数や基本演算を置き、重なる場合は自動配置する。親への誤配置を防ぎ、共有や配線中は拒否する。
- Rust 866件、スキーマ40件、オフライン Chromium 14本に合格。同じ位置に2回追加したときの ID・座標・履歴・再読込を検証。日英の保存ファイルが一致し、CLI でも例の出力が10のまま変わらないことを確認。
- Drag palette items into a private branch, step or cleanup without switching graphs.

## 11HS　枠内を右クリックして追加 / Add from a local palette

- [日英の枠内パレット](phase11hs.md)を追加。For・While・分岐・手順・後始末の空白から定数や基本演算を配置できる。配線とノードのメニューを維持し、Esc 後の Delete を親に渡さない。
- Rust 866件、スキーマ40件、オフライン Chromium 13本に合格。空の枠、余白、共有、古いメニュー、全角検索、変換中、Undo・Redo を確認した。
- Right-click empty space to add a supported node at the pointer, with a version check before insertion.

## 11HT　入力端子の期待型 / Declared input types

- [サブグラフ端子の案内](phase11ht.md)に呼出先の版で宣言した型と、必須・任意、既定値を表示する。接続元の型と配線色を維持する。
- Rust 866件、スキーマ40件、オフライン Chromium 11本に合格。未配線・型違い・別版・省略可能な入力と読み上げ用ラベルを日英で確認。CLI で例の出力 8 を確認した。
- Inspect the declared input type without running the graph or recoloring the source wire.

## 11HU　分岐や手順の出力を指定 / Choose a region result

- [クリックとドラッグによる主出力の変更](phase11hu.md)。分岐や手順の結果を同じ型の別のノードへ切り替えられる。後始末と共有定義には表示しない。
- Rust 866件、スキーマ40件、オフライン Chromium 15本に合格。型違い、未完成の式、追加出力との重複、古い操作、変換中、Undo、保存を検証。日英のファイルは一致し、CLIで分岐と手順の例がともに7を返した。
- Set the output of a private branch or regular sequence step from a compatible source pin.

## 11HV　既存処理を順次領域で囲む / Wrap a selection in a sequence

- [空白からドラッグして手順を作る](phase11hv.md)。外部入力元と外部出力が各1つの基本演算を手順1にまとめ、親の出力IDと接続を維持。操作パネルから外れる定数を確認時に表示し、入れ子の上限を事前確認する。
- Rust 866件、スキーマ40件、オフライン Chromium 17本に合格。日英の取消・Undo・保存再読込、31段から32段への作成と33段目の拒否、CLIで例の出力3を確認した。
- Draw a one-step sequence without changing the wiring of downstream users.

## 11HW　手順と後始末を枠から追加する / Append steps and cleanup

- [手順一覧からの追加](phase11hw.md)に対応。通常手順は直前の結果を、後始末は元の入力を受け取る。定義画面の途中挿入と処理を共通化し、ページをまたぐ追加時は新しい手順にフォーカスを移す。
- Rust 866件、スキーマ40件、オフライン Chromium 19本に合格。入力元の検査追加後に関連4本を再実行した。日英の保存結果は一致し、CLIでも出力3を確認した。
- Append a pass-through step or a single cleanup without leaving the parent diagram.

## 11HX　配線済みの処理をケース分岐で囲む / Draw a case structure

- [配線図での作成例](phase11hx.md)。条件端子と不一致時に返す入力を選んで真偽・文字列分岐を作る。元の出力ID・内部の配線経路・枠外の操作ロックを保ち、確定前にRustで検査する。
- Rust 866件とスキーマ40件に合格。初回はChromium 25本と分岐の境界試験、修正後に関連16本を確認。日英の保存内容は一致し、CLIでも「測定開始」で3、「停止」で2を返した。実機IMEは未確認。
- Wrap a selection in a Boolean or exact text branch, choosing the fallback input explicitly.

## 11HY　枠で選んだキーの編集 / Edit the previewed case key

- [表示中の文字列キーに移動](phase11hy.md)。分岐表で該当行を選択し、重複を修正するときも編集した行に戻す。適用後のプレビューは改名したキーを追い、配線した条件には触れない。
- Rust 866件、スキーマ40件、オフライン Chromium 19本に合格。日英で24キーの2ページ目、変換中の保護、検査中の対象変更、改名・削除・Undoを確認した。Windows IME実機は未確認。
- Focus the displayed key across pages and keep the wired selector unchanged.

## 11HZ　移行 UI の一括点検 / Migration workflow checks

- [シナリオ12の4課題](phase11hz.md)をまとめて検査。初期表示で加算・減算を基本欄に移し、日英の表示範囲と画面往復時の位置・倍率・配線を確認した。
- Rust 866件、スキーマ40件、Chromiumの移行試験18本と全例のブラウザ試験が合格。経験者評価・Windows IME実機は未実施。
- Record automated outcomes separately from the bilingual observer sheet.

## 11IA　四則演算の入力と型診断 / Arithmetic input hints and diagnostics

- [除算の確認例](phase11ia.md)。端子の役割、要求型、接続元と実際の型を日英で表示。除算の誤配線も検証後に強調し、型の昇格に失敗した場合は両入力の型を併記する。
- Rust 867件、スキーマ40件、オフライン Chromium 12本に合格。表示文言の調整後に関連3本を再確認した。CLIでも文字列のTYPE診断と修正後の商6を確認した。
- Identify the dividend and divisor and mark invalid connections from the Rust validator.
