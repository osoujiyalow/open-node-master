# 11DO　非再入呼び出しの受付と取消 / Queue and cancel non-reentrant calls

SUB-007 のネイティブ Rust 用 API です。同じ SerialCalls の複製を共有すると、定義IDと版が同じ処理は submit の受付順に1件ずつ実行されます。ほかの版や定義は並行して動けます。通常の .onm の実行設定は変わりません。

Share clones of one SerialCalls scheduler across native Rust callers. Each definition ID and version has its own FIFO lane, ordered at submit time. Other keys can run concurrently. This does not change default .onm execution.

```rust
use onm_core::GraphRef;
use onm_engine::{SerialCalls, SerialError};
let calls = SerialCalls::default();
let key = GraphRef { id: "計測".into(), version: 1 };
let a = calls.submit(key.clone()).unwrap();
let b = calls.submit(key.clone()).unwrap();
let c = calls.submit(key).unwrap();
assert!(b.cancel_handle().cancel());
assert_eq!(a.run(|| Err::<(), _>("failed")), Ok(Err("failed")));
assert_eq!(b.run(|| 2), Err(SerialError::Cancelled));
assert_eq!(c.run(|| 3), Ok(3));
```

- 未開始の受付は cancel または破棄で取り消せます。開始後は取り消せません。後始末は run に渡す処理の中で完了させます。失敗や巻き戻しでも占有を解きます。
- 先頭の処理を動かせるワーカーを確保してください。後続だけで全ワーカーを塞ぐと進みません。入れ子で待機が必要なら循環防止のため WouldDeadlock を返します。別スレッドの終了待ちなど外部依存は検出しません。

Cancel or drop an unstarted reservation to remove it. Once admitted, finish cleanup inside the callback. Returning an error or unwinding releases the lane. Reserve worker capacity for earlier tickets. Nested runs that would block return WouldDeadlock to prevent cycles. External waits such as thread joins are outside the scheduler.
