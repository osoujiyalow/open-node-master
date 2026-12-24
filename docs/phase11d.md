# 11D　列挙選択、列挙分岐、左揃え / Enums and alignment

## 操作例

1. `python3 editor/build.py` で作成した `target/ONM-Phase11BS.html` を開く。例から [enumeration](../examples/enumeration.onm) を選び、実行する。型 ID は `mode`、選択 ID は 2、分岐結果は 42 になる。
2. 列挙選択ノードを選び、ID 2 の日本語欄を「計測中」から「収録中」に変更する。↑ で先頭に移動し、変更を適用する。保存して英語 UI で再び開くと、同じ ID の英語表示は Measuring のままになる。
3. 操作パネルで ID 0 の Stop に切り替えて実行すると分岐結果は 0。未登録の ID 1 を指定すると検証に失敗する。選択項目を削除した場合は未解決のまま表示されるので、項目を復元するか選択と分岐を修正する。
4. ダイアグラムで複数のノードを選択し、右クリックの「左揃え」かプロパティの同名ボタンを押す。選択したノードの最小 X 座標にそろい、Y 座標と配線は維持される。元に戻す操作で復元できる。

## Walkthrough

Build with `python3 editor/build.py`, open `target/ONM-Phase11BS.html`, switch to English and choose **enumeration**. Run it to see item 2 of type `mode` produce 42. Edit its Japanese caption and move the item up. Apply, save and reopen to confirm that its ID, English label and wiring stay the same. In the front panel, select Stop (ID 0) and run to get 0. A deleted selection remains unresolved until repaired. To align nodes, select at least two and choose **Align left**. Undo restores the old layout.

```sh
cargo run --locked -p onm-cli -- run examples/enumeration.onm
```

## 形式と制限 / Format and limits

- TYP-012、UI-006 は型 ID と符号なし 32 ビットの項目 ID で値を識別する。項目 ID は飛び番にできる。表示名と順序は識別に使わない。日英の翻訳が空なら原名を使用する。
- CTL-004 は同じ型 ID の列挙選択から直接配線する。分岐キーは先頭ゼロのない 10 進 ID。すべての分岐値と既定値は同じ型にする。既定値は登録済み項目の網羅漏れを補う。削除済み ID、重複 ID、存在しない分岐先は拒否する。
- 新ノードは v2 専用。既存の文字列ケースは変更しない。列挙値のサブグラフ引数、状態スロット、型変換、コード変換は未対応。列挙選択と対応する分岐を切り離してサブグラフ化しない。

The v2 operations `enum_select` and `enum_case` use stable type IDs and sparse u32 item IDs. Missing translations fall back to the original name. Use a direct wire from a matching selector. All arms and the optional default must have one output type. A default covers only declared items. Unresolved selections and stale arms are errors. Text cases retain their original behavior. Enum parameters, state slots, casts and code conversion are not supported. Keep enum wires inside one graph.
