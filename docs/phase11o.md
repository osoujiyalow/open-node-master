# 11O　形状変更と転置 / Reshape and transpose

[例題 matrix](../examples/matrix.onm) をエディターで実行する。CLI では `onm-cli run examples/matrix.onm` で同じ結果を確認できる。

入力は 2 行 3 列の `[[1,2,3],[4,5,6]]`。表示器で演算の違いを確認できる。

| 演算 / Operation | 出力 / Result |
|---|---|
| tensor_shape | u64 [2,3] |
| tensor_count | u64 6 |
| transpose | [[1,4],[2,5],[3,6]] |
| reshape ["3","2"] | [[1,2],[3,4],[5,6]] |

転置は行と列を交換する。形状変更は元の順序で新しい行を埋める。例題の形状を `["2","2"]` に変更すると、総要素数が 6 から 4 になるため SHAPE エラーになる。要素を切り捨てたり、不足分を補ったりしない。

どの演算も形式 2 の数値配列を使う。長さ 0 の軸があっても形状を保持する。形状 [0,3] の転置結果は [3,0] で、いずれも総要素数は 0。転置の入力は 2 次元に限る。

## English

Run the matrix example to compare two ways to obtain a 3 × 2 result. Transpose swaps row and column coordinates. Reshape preserves the original row-major order. Change the requested shape to ["2","2"] to see a SHAPE error. The operation never truncates or pads data.

Two separate outputs expose the vector of axis lengths and the total element count as unsigned 64-bit numbers. Empty dimensions survive the operation. Transposing [0,3] gives [3,0], with zero elements in both cases. Only rank-two numeric arrays support transpose.
