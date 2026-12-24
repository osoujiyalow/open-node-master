# 11BV　数値配列定数 / Numeric array constants

例 `early_exit` の For を展開し「＋ 枠内に追加」から「数値配列定数」を選びます。鉛筆で `[1, 2, 3]` を入力し、追加した合計（sum）の入力につなぎます。合計の出力を「次回値」に指定して実行すると、履歴は [6, 6] です。停止判定には元の加算結果を使うため、2回目に終了します。

Expand the **early_exit** For loop. Choose **+ Add inside → Numeric array constant** and edit it to `[1, 2, 3]`. Add a sum node and connect the array to it. Wire the sum to Next. The history is [6, 6]. The original addition still controls Stop, so the loop finishes on its second iteration.

- 空配列 `[]` または有限数だけの一次元 JSON 配列。上限は100万要素、保存形式でプロジェクト全体が8 MiB未満です。配列変更の確定前に Rust の保存処理で検査します。
- Use an empty array or a flat JSON array of finite f64 numbers. The limit is one million elements and the serialized project must remain below 8 MiB. Rust checks a detached draft before applying a changed array.
- 負のゼロを保持します。数値の表記だけを変えても履歴は増えません。共有していないメイン画面の For・While が対象です。
- Negative zero is preserved. Equivalent spellings do not add an undo entry. Available for unshared top-level For and While loops.
