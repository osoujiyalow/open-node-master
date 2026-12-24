# 11ED　デバッグ実行から履歴を収録 / Record calls during debugging

```sh
onm-cli run-record-calls examples/phase25/warmup.onm events.json
onm-cli call-history events.json
```

最初のコマンドは計算グラフを直列デバッグ実行し、新規ファイルに開始と終了を記録します。実行を許可したプロジェクトにだけ使います。2つ目は[記録の読み取り](phase11ec.md)だけです。

- メインは ID 0 です。同じ定義でも呼び出しごとに異なる ID を付けます。ノードを含まないメインにも開始・終了があります。記録には端子の値を含めません。
- 検証エラーでは作成しません。実行中に失敗した場合は後始末を含む履歴を保存し、失敗を返します。既存の保存先や8 MiBを超える記録には書き込みません。
- この経路では通常実行の模擬収録への置き換えや並列化を行いません。Rust の debug_project_with_calls はノードと呼び出しの両方を通知します。監視側からのエラーはデバッグを直ちに中断するため、通常の協調停止と同じ後始末を保証しません。

The first command executes a trusted compute graph in serial debug mode and creates a new event file. The second command only reads that recording. Frame IDs start at zero for main, including an empty main. Each invocation gets a unique ID. The event file contains no port values.

Validation failures produce no file. Runtime failures preserve the recorded history including cleanup, and return an error. Existing destinations and recordings over 8 MiB are rejected. This path does not substitute mock acquisition or use parallel scheduling. The Rust debug_project_with_calls API observes both nodes and calls. An observer error aborts debugging immediately and may bypass cleanup.
