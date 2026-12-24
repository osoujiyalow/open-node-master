# 11FF　ブラウザーで実行別レポートを表示 / Browse reports by run ID

ツリーで「実行別レポート」を開き、[サンプル](../examples/report.json)を読み込みます。実行IDを切り替えると、各項目の単位、有効数、欠測数、平均と試験ごとの判定が表示されます。「—」は有効な標本がない場合の平均です。実測のゼロは0と表示します。試験がない場合は「試験なし」です。

[集計の入力形式](phase11fe.md)はCLIと共通です。計測と試験をそれぞれ100行ずつ確認できます。ファイルを切り替えると前の集計を消去します。開いているグラフを実行したり書き換えたりしません。

Choose Run reports in the tree. Open the [sample](../examples/report.json), then choose a run ID to inspect measurement units, valid and missing counts, means and individual test outcomes. A dash means the mean is unavailable. Zero is shown as 0. A run with no tests is marked No tests.

The viewer uses the [CLI input format](phase11fe.md). Measurements and tests have independent pages of up to 100 rows. Selecting another file clears the previous report. Viewing reports leaves the open graph unchanged and does not execute it.
