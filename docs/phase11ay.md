# 11AY　For の条件付き収集 / Conditional collection

例題 [collect](../examples/collect.onm) で、初期値 2 に 1 ずつ加え、4 を超えたら停止する。3 を超えた値だけを採用すると、全履歴 [3, 4, 5] に対し、採用値は [4, 5]、反復番号は [1, 2] になる。停止を決めた回も採用の対象になる。

- For 出力を collect に直接配線する。採否は本体で公開した真偽値の出力を指定する。収集する値には主出力または本体で公開した数値を使う。
- 0 回または全件不採用なら数値の空配列を返す。実行前に公開範囲と型を検査する。
- v2 専用。現段階で収集する値は通常の数値に限定する。判定も実行の作業量上限に含み、採用した値の容量を実行時に計上する。

In **collect**, increment the state from 2 until the new value exceeds 4. Keep values above 3. The history is [3, 4, 5], the accepted values are [4, 5] and their zero-based indices are [1, 2].

Connect the For output directly to collect. Choose an exported Boolean as the acceptance flag. Collect the numeric main result or a numeric export. Each collector has its own array and includes the stopping iteration if accepted. Zero iterations and no matches both return an empty numeric array. This v2 operation currently supports ordinary numeric values only.
