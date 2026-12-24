# 11FC　ブラウザーで基準値と実測値を比較 / Compare reference and measured values offline

プロジェクトツリーの「回帰比較」を開きます。手入力では基準値に `[100,100,0]`、実測値に `[102,103,1]`、絶対許容差に `1`、相対許容差に `0.01` を入力して比較します。0から数えた位置1の実測値103だけが許容差を超えます。

ファイル欄で[サンプルJSON](../examples/regression.json)を選ぶと、ファイルの値だけで自動比較します。どちらも[CLIと同じ判定](phase11fb.md)で、長さの違いを含む差分を100件ずつ表示します。入力を編集すると結果を消去します。比較はグラフの実行、編集、機器の操作を行いません。

Choose Regression in the project tree. Enter the arrays and tolerances above or select the [sample JSON](../examples/regression.json) for automatic comparison using only file contents. The same [CLI comparison](phase11fb.md) reports only index 1 in this example. Differences include missing entries, with 100 rows per page. Editing inputs clears the verdict. Comparison leaves the graph untouched and does not execute nodes or access devices.
