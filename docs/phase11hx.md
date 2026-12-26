# 11HX　配線済みの処理をケース分岐で囲む

[移行 UI 要求](requirements/migration-ui.md)と[条件分岐 CTL-003](requirements/operation-specs.md)に沿って、真偽値または文字列を条件に、既存の演算を実行するか選べる。操作パネルの文字列を「測定開始」にすると 2 に 1 を足し、「停止」にすると元の 2 を返す例で試せる。

## 配線図で作る

1. [練習用の図](audit/phase11hx/start.onm)を開く。上段の selector は文字列「測定開始」、seed は数値 2。
2. 配線図の空白を右クリックし、[ケース分岐で囲む](audit/phase11hx/menu-ja.png)を選ぶ。下段の定数 1 と加算「次の値」を[まとめて囲む](audit/phase11hx/draw-ja.png)。先に選択し、ノードの右クリックからも作成できる。
3. 条件の端子に selector を選び、「測定開始」と入力して変換を確定する。定数の値をそのまま使うこともできる。それ以外のときに返す入力には seed を選ぶ。
4. 「ケース分岐を作成」を押す。定数 one は枠内へ移るため、操作パネルからは外れる。元の接続先と出力 ID は変わらない。作成直後の Undo 1 回で元に戻せる。
5. 操作パネルで selector を変更して実行する。[測定開始の例](audit/phase11hx/done.onm)は 3、[停止の例](audit/phase11hx/stop.onm)は 2 を返す。枠の上部にあるプレビューを切り替えても、実行する分岐は配線された値で決まる。

| 作成前の確認 | 作成したケース分岐 |
|---|---|
| ![条件と既定の入力を選択](audit/phase11hx/dialog-ja.png) | ![測定開始のときに実行する加算](audit/phase11hx/card-ja.png) |

## 対象と制約

- 枠外へ渡す結果は 1 つ。元の入力から結果と同型の値を 1 つ選んで、不一致時に返す。真偽値では真のとき、文字列では指定キーと完全一致したときだけ囲んだ処理を実行する。新規作成時の文字列キーは 1 件。作成後に分岐表を編集できる。
- 対象は数値、真偽値、文字列、数値配列の基本演算。条件用の端子は枠外に用意する。囲んだ結果に依存する条件、境界をまたぐ順序指定や専用端子などは対象外。
- 空文字、空白、結合文字を区別する。入力欄の改行は LF になる。既存の定数に CR や CRLF があるときは「定数の値をそのまま使用」で元の文字列を保持できる。
- [日英の操作試験](../editor/test_draw_branch.py)は Chromium の入力変換イベントを使う。別言語での保存再読込と 3 → 2 → 3 の切替を確認した。Windows の日本語 IME 実機試験と経験者の受入評価は別途必要。
- [分岐の境界試験](../editor/test_wrap_branch.py)は未選択側のゼロ除算、条件と入力を兼ねる端子、配線経路、枠外の操作ロック、無関係な未配線ノード、入れ子、検証中の変更も確認する。Rust で作成候補を検査し、実行せずに確定する。

## English

Open the [starting diagram](audit/phase11hx/start.onm). Right-click blank space, choose [Draw case](audit/phase11hx/menu-en.png), then [enclose the constant 1 and addition](audit/phase11hx/draw-en.png). [Choose selector and seed](audit/phase11hx/dialog-en.png) and use the exact text constant 測定開始. Create the case structure. The [matched branch](audit/phase11hx/card-en.png) returns 3. Change the wired text to 停止 to get 2. Previewing a different branch does not change the wired selector. Boolean conditions run the enclosed operations only when true. A fallback must use an incoming value of the output type.
