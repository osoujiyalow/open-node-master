# 11AA　間引きとチャネル分離 / Sampling and channel separation

[例題 stride](../examples/stride.onm) を開くと、0 から 4 の標本を使って、間隔 2 の間引きと 2 チャネルへの分離を比較できる。

| 操作 / Operation | 結果 / Result |
|---|---|
| 開始 0・間隔 2 / Start 0, step 2 | [0, 2, 4] |
| 2 チャネル / Two channels | ch0 = [0, 2, 4], ch1 = [1, 3] |
| 3 チャネル / Three channels | ch0 = [0, 3], ch1 = [1, 4], ch2 = [2] |

間引きの開始位置は i64、間隔は u64 で配線する。間隔 0 は無効。開始位置が末尾と等しい場合は空配列となる。入力は 1 次元の数値配列で、要素型は変わらない。

分離ノードでチャネル数を 3 に設定し、追加出力端子を ch2 に変更すると最後の列を取り出せる。すべての列を同時に表示するには、追加出力端子と表示器を列ごとに接続する。主出力は ch0。チャネル数は配線前に端子を決定できるよう、ノード設定として保存する。この実装では資源制限を 1,024 列とし、空列も保持する。

## English

Run `onm-cli run examples/stride.onm`. Stride returns only selected samples, while separation distributes every sample in order, including an incomplete final group. An i64 start at the end produces an empty result. A u64 step of zero is invalid.

Set the channel count to 3 and pick ch2 on the secondary port to see [2]. The primary output always carries ch0. Use one additional port per extra channel. The count is a saved node setting, limited to 1 through 1,024. Empty channels keep their original element type. This example accepts rank-one numeric tensors.
