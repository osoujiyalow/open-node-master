# 11AI　配列の構築と補完 / Stacking and padding arrays

[例題 stack](../examples/stack.onm) は、数値を並べて 1 次元配列を作り、配列を重ねて行列にする。補完付きのノードでは最初の端子で補完値を指定する。

| 入力 / Inputs | 操作 / Operation | 結果 / Result |
|---|---|---|
| [1,2], [3,4] | 通常 / Stack | [[1,2],[3,4]] |
| [1,2], [3] | 通常 / Stack | SHAPE, input=1 |
| 0, [1,2], [3] | 補完付き / Pad and stack | [[1,2],[3,0]] |

追加出力端子 valid は元の要素を true、補った位置を false で示す。入力に 0 がある場合も補完値の 0 と区別できる。補完値を 9 に変えると右下だけが変わり、valid は変わらない。

同じ数値型の入力を使う。配列を積むと先頭に新しい軸が加わる。補完付きの場合も入力配列の次元数はそろえ、各軸の末尾側を最大長まで補う。エラーの端子番号は 0 から数える。

## English

Run `onm-cli run examples/stack.onm`. Stack takes numeric scalars of one type or numeric tensors of identical type and shape. The first axis follows input order. Padding takes a fill scalar first and then tensors of the same type and rank. It extends each axis at the end to the maximum length. The valid port distinguishes original elements from padding even when both have the same value.
