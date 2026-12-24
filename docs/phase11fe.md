# 11FE　実行ID別の計測・試験集計 / Summarize measurements and tests by run ID

[サンプル](../examples/report.json)を集計します。ファイル名に - を指定すると標準入力も使えます。

```sh
onm-cli report examples/report.json
```

試験Aでは所要時間2 ms、欠測、4 msから、有効2件、欠測1件、平均3 msを返します。試験Bでは欠測1件だけなので平均は null です。

- profiles に run_id、metric、unit、samples を指定します。数値は有限な f64、欠測は null です。実行ID、項目名、単位がすべて一致する記録だけをまとめ、全有効標本の平均を求めます。異なる単位の自動換算は行いません。
- tests には run_id、name、passed を指定します。実行内の同名試験は重複エラーです。1件でも不合格なら実行別判定は false、全件合格で true、試験がなければ null です。試験だけの実行も表示します。
- 入力は1 MiBまでのUTF-8 JSONです。重複キー、不明項目、空白だけの識別子、数値範囲外の標本は拒否します。試験の実行や機器の操作は行いません。

The [sample](../examples/report.json) pools 2 ms, a missing value and 4 ms into a mean of 3 ms for run A. Run B has no valid samples, so its mean is null. Use a dash for stdin. The input limit is 1 MiB of UTF-8 JSON.

Group profiles by exact run ID, metric and unit. Each finite sample has equal weight. Null denotes a missing sample. Tests must have distinct names within a run. The verdict is false if any test failed, true if all passed, and null if no tests were supplied. Runs with only tests are retained. The report aggregates supplied observations without invoking nodes, tests or instruments.
