# 11R　部分配列・挿入・連結 / Slice, insert and concatenate

[例題 tensor_ranges](../examples/tensor_ranges.onm) を開くか `onm-cli run examples/tensor_ranges.onm` を実行する。位置と軸は 0 から数える。

| 操作 / Operation | 入力と指定 / Inputs and settings | 結果 / Result |
|---|---|---|
| tensor_slice | [[1,2,3],[4,5,6]]、開始 ["0","1"]、個数 ["2",null] | [[2,3],[5,6]] |
| tensor_insert | [1,4] の位置 1 に [2,3] | [1,2,3,4] |
| tensor_concat | [[1],[2]] と [[3],[4]] を軸 1 で連結 | [[1,3],[2,4]] |

各軸の個数は `null` で末尾まで、`"0"` で 0 個を表す。例題の個数を `["2","3"]` に変えると、列の残りは 2 個なので軸 1 のエラーになる。挿入は 1 次元配列の指定位置の直前に行う。軸長と同じ位置に指定すれば末尾に追加する。連結時は指定した軸以外の長さをそろえる。

## English

Use one starting index and count per axis. A null count means through the end. A zero count gives an empty extent. At the axis end either choice is valid. A request beyond the remaining data reports the axis instead of shortening the slice.

Insertion accepts two rank-one tensors of the same element type. Concatenation joins two tensors of the same rank and type along the chosen axis. Other dimensions must agree. Changing the example axis to 0 produces a four-row column.

挿入する 2 つの入力には 1 次元の形状が必要。型付きベクトルは先に `reshape` で要素数と同じ長さの軸を 1 つ設定する。

For insertion, convert a typed vector with `reshape` first. Use a single axis whose length matches the element count.
