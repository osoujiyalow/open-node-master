# 11Q　配列の初期化・置換・反転 / Fill, replace and reverse

[例題 tensor_edit](../examples/tensor_edit.onm) を選んで実行する。CLI では `onm-cli run examples/tensor_edit.onm` で試せる。元の行列と変更後の行列を並べて確認できる。

| 出力 / Output | 設定 / Setting | 値 / Value |
|---|---|---|
| filled | tensor_fill ["2","3"] | [[7,7,7],[7,7,7]] |
| original | 変更前 / Source | [[1,2],[3,4]] |
| replaced | tensor_replace ["1","0"] → 9 | [[1,2],[9,4]] |
| rows | tensor_reverse 0 | [[3,4],[1,2]] |
| columns | tensor_reverse 1 | [[2,1],[4,3]] |

添字と軸は 0 から数える。置換値には配列と同じ要素型を使う。軸の長さが 0 の配列も形状を保つ。要素数が 100 万を超える場合や実行時のメモリ上限を超える場合は、初期化用の配列を確保する前に処理を止める。

## English

Run the example to compare the source matrix with each independent result. Fill uses the type of its numeric input. Replace changes one element in a copy and requires the same scalar type. Axis 0 reverses the rows and axis 1 reverses the columns. Both indices and axes are zero-based.

Dimensions and indices use decimal strings in the v2 document. A zero extent preserves the shape of an empty result. Fill checks the element count and the remaining memory budget before allocating the output.
