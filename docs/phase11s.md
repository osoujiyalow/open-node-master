# 11S　数値列の順序 / Numeric sequence order

[例題 tensor_order](../examples/tensor_order.onm) を選ぶか、`onm-cli run examples/tensor_order.onm` を実行する。すべての操作に同じ 1 次元の数値配列 [3,1,2,1] を渡す。

| 操作 / Operation | 結果 / Result |
|---|---|
| 昇順 / Ascending | [1,1,2,3] |
| 降順 / Descending | [3,2,1,1] |
| 右へ 1 / Rotate right by one | [1,3,1,2] |
| 重複除去 / Unique | [3,1,2] |

移動量を −1 に変更すると左に 1 つ回転し、[1,2,1,3] になる。正負のゼロは等しいものとして扱い、並べ替えは同値の要素の順序を保つ。重複除去は最初に出現した値を残す。浮動小数点数は格納値で比較し、表示桁や許容差を使わない。

## English

All three operations take a rank-one numeric tensor. Sort preserves the order of equal values in either direction. Unique keeps the first occurrence of each value in input order. Both compare stored numeric values exactly, including equality of signed zeros. Rotate uses a signed decimal shift. Positive shifts move right, negative shifts move left, and an empty input stays empty.

プロジェクト定数の NaN と無限大は従来どおり使用できない。Nonfinite literals remain invalid in project documents.
