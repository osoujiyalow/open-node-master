# 11BB　真偽値の条件付き収集 / Collect Boolean values

例題 [bool_collect](../examples/bool_collect.onm) は初期値 false を毎回反転し、4 回目で停止する。最初の回を除外し、反復番号 1、2、3 の結果を収集する。反転後の値は [false, true, false]、反転前は [true, false, true]。採用条件が真なら、値そのものが偽でも結果に入る。

採用した真偽値を 1 次元の真偽値配列に格納する。0 回または全件不採用でも長さ 0 の真偽値配列を返す。収集値と条件に同じ内部ノードを指定した場合も、追加出力には一度だけ登録する。

The **bool_collect** example toggles the state four times and skips the first sample. Iterations 1, 2 and 3 produce [false, true, false]. The acceptance condition determines whether to keep the sample. The value itself may be false. With no matches, the result remains a rank-one Boolean tensor of length zero.
