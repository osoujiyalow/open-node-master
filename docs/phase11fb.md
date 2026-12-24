# 11FB　許容差を使った回帰比較 / Regression comparison with tolerances

[サンプル](../examples/regression.json) の基準値と実測値を同じ位置で比較します。プロジェクトの実行や機器へのアクセスはありません。

```sh
onm-cli regression examples/regression.json
onm-cli regression - < examples/regression.json
```

判定式は `abs(measured - reference) <= absolute + relative * abs(reference)` です。基準100、絶対許容差1、相対許容差0.01のとき、102は合格し103は不合格です。基準0では絶対許容差だけが効きます。

- `passed` は全件合格したときだけ真です。サンプルでは添字1だけが不合格です。添字は0から始まります。両方が空なら差分はありません。
- `differences` は不合格の位置だけを昇順で返します。理由は許容差超過、基準値不足、実測値不足です。不足した値は null です。比較処理自体が成功すれば終了コードは0です。自動試験では必ず passed を確認します。
- CLIでは1 MiB以内のUTF-8 JSON、各列5万件までの有限な数を使用します。負の許容差、重複キー、不明項目、f64 でゼロに丸められる非ゼロの入力はエラーです。Rust API の onm_core::regression::compare は非有限な値を不合格、非有限な許容差をエラーとします。

Compare the [sample](../examples/regression.json) using the commands above. The relative term uses the magnitude of the reference. Equality passes. Only index 1 fails in this example. The comparison never executes a graph or accesses instruments.

Inspect passed for the verdict. Exit status zero means the comparison ran successfully, including when differences exist. Differences list only failures in ascending zero-based order. A missing value is null. Two empty arrays pass. The CLI accepts finite numbers in UTF-8 JSON up to 1 MiB and 50,000 entries per array. Negative tolerances, duplicate keys, unknown fields and nonzero inputs that underflow to zero are rejected. The Rust API also reports non-finite samples as failures and rejects non-finite tolerances.
