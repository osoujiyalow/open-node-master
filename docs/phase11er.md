# 11ER　Forで2本の配列を使う / Iterate over two arrays

[1本目の要素入力](phase11eq.md)を追加した For に、別の数値配列から「要素入力」へ配線します。長さの扱いを選び「追加」を押します。枠内で「今回の要素 B」の出力を使いたい演算へつなぎます。

- 既定では配列長が違うと実行時に ARRAY_LENGTH_MISMATCH で停止します。長さを比較した後に回数の上限を適用します。
- 「短い配列の末尾で終了する」を選んだ場合は2本の配列長と元の回数の最小値まで反復します。上限が0または片方が空なら本体は実行しません。
- 1本目の配列引数は末尾にあり、要素を取り出す処理と回数計算が残っている必要があります。1本目の回数計算は他の接続先で使用されている可能性があるため残します。2本目の追加は1回で取り消せます。

Connect another numeric array to Elements on a For with the [first indexed inlet](phase11eq.md). Choose the length policy, select Add, then wire Current element B inside the frame.

Unequal lengths raise ARRAY_LENGTH_MISMATCH by default, before applying the original count cap. Opting into the shorter length bounds iteration by both lengths and the original count. Zero iterations skip the body.

The first array must remain the last parameter with its indexing and count logic intact. The prior count calculation remains available to existing consumers. Undo the second addition in one step.
