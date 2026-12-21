# 11AC　選択マスクと全要素判定 / Masks and all-elements tests

[例題 mask](../examples/mask.onm) は、配列 [7, 8, 7] のどの位置を残すかを真偽値で指定する。追加出力端子 indices は元の 0 起点の添字を返すので、同じ値が何度現れても区別できる。

| マスク / Mask | 抽出結果 / Selected | 元の添字 / Indices | 全要素が真 / All |
|---|---|---|---|
| [true, false, true] | [7, 7] | [0, 2] | false |
| [true, true, true] | [7, 8, 7] | [0, 1, 2] | true |
| [false, false, false] | [] | [] | false |

真偽値配列ノードの形状は `["3"]`、要素は `[true,false,true]` のように指定する。数値配列とマスクの長さが一致しない場合、MASK_LENGTH で両方の長さを報告する。全要素判定は多次元でも全軸を対象とし、空の真偽値配列には true を返す。

## English

Run `onm-cli run examples/mask.onm`. A true entry keeps the numeric sample at the same position. The primary output preserves the input order and numeric type. Attach an additional port with ID indices to retrieve the original zero-based u64 positions. Both inputs must be rank one with equal lengths.

Edit the boolean tensor using a shape of decimal strings and a flat list of JSON booleans in row-major order. The all-elements test accepts any supported rank, including shapes with no elements. It returns true when no element is false.

真偽値配列をサブグラフの引数にする機能は未対応。抽出の対象は数値配列に限る。エディターでは全表示器が出力する真偽値配列を合計 100 万要素までとする。保存時は整形版が 8 MiB を超える場合だけ空白を省き、なお上限を超える場合は保存を拒否する。

Boolean tensors cannot yet be subgraph parameters. The editor limits displayed boolean tensors to one million elements across all outputs. If indented JSON exceeds 8 MiB, the encoder tries compact JSON in the same canonical order before reporting a size error.
