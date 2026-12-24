# 11FA　プローブで過去の出力を確認 / Inspect earlier probe outputs

ノードにプローブを設定し、デバッグの一時停止中や終了後にウォッチ欄の「履歴」を開きます。1から始まる発火番号を指定し、「確認」で出力の型、値、フレームを表示します。グラフID・版・ノードごとに完了順で数えます。観測のために実行を進めることはありません。

- 「未発火」はその番号の確定出力が届いていない状態です。「履歴失効」は確定した出力が保持範囲から外れた状態です。
- 履歴は全ノード合計で直近1,024件、かつデバッグ完了イベントのUTF-8本文合計2 MiB以内です。各ノードの最新値は従来のウォッチにも保持します。大きな値には[既存の省略表示](phase5.md)を使います。
- 記録は実行中のメモリだけに保持します。再実行・文書切替・デバッグのリセットで消去します。設定ファイルに値は保存しません。

Set a probe and choose History in Watch while paused or after a debug run. Inspect a one-based firing to read the recorded type, value and frame without executing a node. Completions are numbered per graph, version and node. Pending means the requested completion has not been received. Expired means the record was evicted.

The rolling log retains at most 1,024 completions and 2 MiB of UTF-8 event bodies across all nodes. Watch retains each latest value separately. Large values use [bounded previews](phase5.md). History stays in memory and clears on a fresh run, document change or debugger reset. Settings files exclude these snapshots.
