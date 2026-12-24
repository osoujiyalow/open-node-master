# 11DP　呼び出しごとに独立したサブグラフ実行 / Isolated subgraph invocations

[SUB-006・007](requirements/operation-specs.md#sub-006再入呼出) · [試験 / Tests](../crates/onm-engine/tests/invoke.rs)

Rust から定義の ID・版と引数を指定し、メインを実行せずに呼び出せます。入力の型・必須端子・既定値は通常の call と同じ規則です。成功時は呼び出し ID、主出力、名前付き出力を返し、失敗時は途中結果を破棄します。明示的な共有資源は呼び出し側で同期してください。

Rust hosts can call a versioned definition directly without running main. The planner applies the ordinary call rules for types, required ports and trailing defaults. Success returns the correlation ID, primary value and named exports. A failure discards the local frame. Synchronize any explicitly shared resources separately.

```rust
use onm_engine::{invoke_subgraph, SerialCalls};
// defs, key and args come from the host.
let a = invoke_subgraph(defs, key, args, 41, 1)?;
let queue = SerialCalls::default();
let pending = queue.submit(key.clone()).unwrap();
let ticket = pending.ticket();
let b = pending.invoke(defs, args, 1).unwrap()?;
assert_eq!(b.call_id, ticket);
```

- 再入呼び出しは毎回専用の実行領域を使います。ID は呼び出し元が管理します。並行して呼び出せますが、jobs は単一サブグラフ内の並列実行を保証しません。
- 非再入の場合は[同じキュー](phase11do.md)を共有します。予約した定義と受付番号で実行し、受付エラーと実行エラーを区別します。この指定はホスト側の操作で、保存形式には追加しません。

Each reentrant invocation owns its runtime. The host assigns correlation IDs. Separate calls can overlap, but jobs does not guarantee parallel nodes within one invocation. For non-reentrant work share a scheduler. PendingCall::invoke uses the reserved definition and ticket, returning admission and execution errors separately. This is a host API with no new persisted setting.
