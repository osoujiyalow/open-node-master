# 11U　最大値・最小値と位置 / Extrema and indices

[例題 tensor_extrema](../examples/tensor_extrema.onm) を実行する。CLI では `onm-cli run examples/tensor_extrema.onm` を使う。

1 次元の数値配列 [5,1,5,1] で、最大値 5 の位置は 0、最小値 1 の位置は 1 になる。同じ値が複数あるときは、最初の位置を返す。空列は EMPTY_EXTREMA となり、結果は返さない。

| 出力 / Output | 接続 / Connection | 型 / Type | 値 / Value |
|---|---|---|---|
| 最大値 / Maximum | 主出力 / Primary | u8 | 5 |
| 最大位置 / Index of maximum | max_index | u64 | 0 |
| 最小値 / Minimum | min | u8 | 1 |
| 最小位置 / Index of minimum | min_index | u64 | 1 |

追加出力端子を演算ノードに直接接続し、表の端子 ID を選ぶ。値には入力配列の要素型を使い、添字は 0 から数える。

## English

Run the example with the editor or CLI. The primary output is the maximum. Connect an output port directly to the extrema node and select a port ID from the table to read the other results. The values retain the input element type. Ties use the first zero-based index. An empty sequence reports EMPTY_EXTREMA.
