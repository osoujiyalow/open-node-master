# 11W　値の比較 / Comparing values

[例題 relations](../examples/relations.onm) を選ぶか `onm-cli run examples/relations.onm` を実行する。左の入力は i8 の 7、右は u8 の 7。共通の整数型 i16 で比較する。

| 出力 / Output | 演算 / Operation | 7 と 7 | −1 と 7 |
|---|---|---|---|
| same | = | true | false |
| different | ≠ | false | true |
| below | < | false | true |
| at_most | ≤ | true | true |
| above | > | false | false |
| at_least | ≥ | true | false |

左の値を −1 に変更して再実行する。型の全範囲を保てない i64 と u64 の組合せは明示変換が必要になる。数値の比較に許容差は使わない。正負のゼロは一致する。真偽値、文字列、検索位置の有無を含む結果には、同じ型同士で一致・不一致を使える。結合文字を自動変換しない。非有限値は引き続きプロジェクトの定数にできない。

## English

Run the example, then change the left value to −1 and compare the outputs with the table. Numeric comparisons use a common type that preserves both input ranges. An i64 and a u64 require explicit conversion. Signed zeros compare equal. Equality and inequality also accept pairs of booleans, text or optional indices. Text comparison uses the original Unicode sequence. Arrays and enumerations are outside this example's comparison support.

既存の `greater` は編集中の未配線ノードを読み込める従来のスキーマを維持する。実行前の型検査では比較演算すべてに 2 入力が必要。検索結果をサブグラフの外から引数として渡すことはできないため、抽出時は検索ノードを含める。

Legacy documents can retain an unwired `greater` node during editing. Runtime validation requires two inputs for all comparisons. When extracting a comparison of optional indices, include the search nodes in the selection because optional results cannot be declared as parameters.
