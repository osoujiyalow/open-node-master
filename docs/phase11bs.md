# 11BS　フィードバック / Feedback (CTL-011)

例の `accumulator` を開き「状態」で初期値を 5 にします。操作を3行とも「フィードバック」に変え、順に `[10]`、`[10]`、`[20]` を入れて実行します。
Open the accumulator example, choose State and set the initial value to 5. Select Feedback for all three steps and use the following inputs.

| 引数 / Arguments | 直前の値 / Feedback output | 更新後 / Current | 変更通知 / Change |
|---|---:|---:|---|
| [10] | 5 | 10 | Yes |
| [10] | 10 | 10 | No |
| [20] | 10 | 20 | Yes |

設定と同じく引数は同じ型の値一つです。実行し直すか初期化すると初期値から再開します。同じ値でも版は進みます。型エラー時は値も版も変わりません。通常の配線で遅延のない循環を作ると検証に失敗します。

Supply one value of the state type. A new run or reset restores the initial sample. Equal values still advance the version. A type error leaves state and version intact. Ordinary instantaneous wire cycles still fail validation.

```sh
cargo run --locked -p onm-cli -- state run examples/state/accumulator.onm examples/state/feedback.json
```

CLI の `feedback` 行だけに `previous` が加わります。`value` は更新後の値です。Rust の `Handle::feedback` は更新と直前値の取得を一度のロックで行います。状態操作として実装し、キャンバス上の新規ノードや保存形式の変更はありません。

Only feedback rows add a previous field. The value field still shows the current state. Rust's Handle::feedback exchanges the sample under one lock. This is a state operation. The canvas node set and project format are unchanged.
