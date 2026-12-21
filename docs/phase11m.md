# 11M　補正としきい値の判定 / Correction and threshold checks

[例題 comparison](../examples/comparison.onm) をブラウザーの例題一覧から選んで実行する。CLI では `onm-cli run examples/comparison.onm` を使う。

| 出力 / Output | 計算 / Expression | 結果 / Result |
|---|---|---|
| corrected | u8(255) + i8(−1) | i16(254) |
| at_low | 254 ≥ 254 | true |
| at_high | 254 ≥ 255 | false |

補正用サブグラフの呼出し `adjust` から第2入力の線を外すと、実行前の検査が `ARITY` と必須端子 ID「補正」を報告する。第1入力も外すと `value` と「補正」を端子順に表示する。2回元に戻して再実行すれば表の値に戻る。0 と false は接続済みの値として扱う。末尾の任意端子は省略できる。

形式 2 の `greater_equal` は両方の型の全範囲を表せる共通型で比較する。i64 と u64 のように共通型のない組合せには明示変換が必要。+0 と −0 は等しい。内部演算で片方でも NaN の場合は偽を返す。プロジェクトの非有限定数は引き続き拒否する。

## English

Run the comparison example in the editor or CLI. Disconnect the second input of the ordinary subgraph call to see the missing port ID before execution. Disconnect both to see all missing required IDs in port order. Undo twice and run again to restore the results above. An explicit zero or false counts as connected. Optional trailing parameters may be omitted.

The v2 operation `greater_equal` uses a common numeric type that preserves both input ranges. Signed zeros compare equal. Internal comparisons with NaN return false, while nonfinite project literals remain invalid. This example covers the scalar part of [scenario 5](requirements/scenarios.md). It does not exercise array indexing.
