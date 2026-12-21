# 11T　削除した要素の取出し / Returning removed elements

[例題 tensor_split](../examples/tensor_split.onm) を選ぶか `onm-cli run examples/tensor_split.onm` を実行する。主出力には残りの配列が出る。取り除いた要素を使う場合は「追加出力端子」ノードを削除または行列分離ノードに直接接続し、端子 ID を `removed` にする。

| 操作 / Operation | 主出力 / Remainder | removed |
|---|---|---|
| [1,2,3,4] の位置 1 から 2 個を削除 | [1,4] | [2,3] |
| [[1,2,3],[4,5,6]] から列 1 を分離 | [[1,3],[4,6]] | [2,5] |
| 同じ行列から行 1 を分離 | [[1,2,3]] | [4,5,6] |

位置は 0 から数える。列数や行数が 1 の場合でも、分離後に長さ 0 の軸を残す。削除は先頭から末尾までの位置を指定でき、末尾なら個数 0 だけが有効。元の配列は変化しない。

## English

Both operations return the remaining tensor on the primary wire. To retrieve the removed elements, connect a port node directly to the operation and use the ID `removed`. The port returns a rank-one array of the same element type in the original order.

Delete accepts a start position and count on a one-dimensional array. Splitting a matrix extracts a row or column at a zero-based position. Extracting the last row leaves a zero-height matrix. Extracting the last column leaves a zero-width matrix.
