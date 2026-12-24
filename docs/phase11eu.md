# 11EU　配線の通過記録 / Record wire transfers

```sh
onm-cli run-record-transfers examples/early_exit.onm run-01 transfers.json
onm-cli replay-transfers transfers.json 2
```

1行目は実行を許可した計算グラフを直列デバッグ実行し、指定した実行IDで新規ファイルに記録します。2行目は[記録だけを読み取り](phase11et.md)、通過回数と2倍速の再生時刻を計算します。

ノードの処理直前に渡された入力を、時刻・グラフと版・呼び出し番号・接続元と接続先・入力番号で記録します。入力値、順序指定、未接続の省略引数は記録しません。同じ出力を2端子に渡す場合は2件です。時刻は記録処理の負荷を含むソフトウェア上の観測時刻です。

既存ファイルへの上書きは拒否します。実行前の検証失敗では新規ファイルを作りません。観測開始後の失敗や8 MiB上限到達では記録済みの範囲を保存し、incomplete を真にします。上限で打ち切るのは記録だけです。

The first command runs a trusted compute graph under the serial debugger and writes a new trace. The second only reads it. Events describe observed input delivery immediately before a node runs, including the frame and zero-based slot. They exclude values, ordering dependencies and omitted defaults. Observation times include instrumentation overhead.

Existing files are protected. Validation failures produce no file. A failure after observation begins or an 8 MiB cutoff marks the saved prefix incomplete. The size cutoff stops recording while allowing execution to continue.
