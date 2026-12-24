# 11EC　呼び出し履歴 / Call history

[DBG-011](requirements/operation-specs.md#dbg-011呼出履歴) · [イベント例 / Sample](../examples/call_history.json)

```sh
onm-cli call-history examples/call_history.json
```

記録済みの開始・終了イベントを読み、開始順で履歴を返します。グラフは実行しません。呼び出しごとに一意の u64 ID を使い、同一定義の繰り返しや再帰も個別に識別します。同期親 parent と非同期起動元 origin は別に記録します。例の ID 4 では同期親 99 が未記録で、非同期起動元 2 は終了後も参照できます。

- none は ID 指定なし、known は開始時までに記録済み、missing は参照先の記録なしです。後から同じ ID が現れても過去の関係を補完しません。終了済み ID も記録済みとして扱い、実行時の因果関係は推測しません。
- 終了状態は succeeded、failed、cancelled のいずれかです。終了イベントのない呼び出しには null が入ります。開始や終了の重複、開始記録のない終了は拒否します。

Read recorded events without running a graph. Output follows start order. Use a unique u64 ID for each invocation, including recursion. Synchronous parent and asynchronous origin are independent. Call 4 in the sample refers to an unrecorded parent 99 and an already ended origin 2.

Links distinguish an absent ID (none), a previously recorded start (known) and an unseen reference (missing). Resolution reflects the records available at start time, including finished calls. Later arrivals never backfill missing links. Status is succeeded, failed, cancelled or null if unfinished. Duplicate starts, duplicate ends and ends without a start are rejected.
