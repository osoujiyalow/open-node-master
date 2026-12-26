# 11GE　反復間の値と配列要素 / State transfers and array elements

For と While を展開すると、左の初期値に「▶ 前回値」、右の最終値に「次回値 ▶」が並びます。最初の反復は初期値を受け取り、反復ごとに次回値が次の反復へ渡ります。回数 0 の For は初期値を返します。

配列の引数を反復番号で直接参照する場合は、入力と内部の配列に [i]、読み取りノードに「今回の要素」と表示します。配列全体も引き続き利用できます。固定添字だけの読み出しや間接的に計算した添字は対象外です。この記号は長さ制限や範囲の安全性を保証しません。保存内容・実行規則に変更はありません。

Expand a For or While to see Previous beside Initial and Next beside Final. The seed supplies the first iteration. The next value feeds the following iteration. A zero-trip For returns the seed.

The diagram marks a direct array read by the iteration parameter with [i] on the corresponding argument and Current element on the read. The full array remains available. Fixed and computed indices are outside this check. The marker makes no assertion about bounds or trip counts. Storage and execution are unchanged.
