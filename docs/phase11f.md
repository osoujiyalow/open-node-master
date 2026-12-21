# 11F　購読イベントの待機 / Waiting for subscribed events

## 状態保持サブグラフで試す

`cargo run --locked -p onm-engine --example event_wait` で [積算](../examples/state/accumulator.onm) を読み込む。読出しだけでは通知されない。42 を加算した結果を「合計」から display に通知し、次の待機では仮想時刻を 100 ns に進める。期限切れは 1 回だけ出力される。

- `EventBus::wait(&[id], Some(100))` は購読 ID の集合と絶対期限を受け取る。時刻は 0 ns 開始。期限なしは `None`。同じ時刻で期限を優先するには、発火前に `advance_to` で時刻を進める。
- 存在しない購読や待機中の解除は `Closed(id)`。複数の対象に同時に届くときは登録順で最初の購読を返す。旧値と新値は同じ通知の受信先で共有する。
- 待機結果は複製したハンドルも含めて `take()` で一度だけ受け取れる。取消、終了、期限切れは個別に判定できる。バスの破棄で未完了の待機は終了する。

これは Rust API。時計を進めるのは呼出側で、OS のタイマーや実機への接続は使わない。エディターの汎用待機ノードと .onm の新しい命令は含まない。

## Try the stateful subgraph

Run `cargo run --locked -p onm-engine --example event_wait`. Reading state leaves the wait pending. Adding 42 to the accumulator triggers a change notification. A second wait times out exactly once when the caller advances the virtual clock to 100 ns.

Pass subscription IDs and an optional absolute deadline to `EventBus::wait`. Advance the monotonic clock from zero using `advance_to` before firing events at the new time to give due deadlines priority. An absent or removed subscription closes the wait. Simultaneous deliveries use registration order and share the same payload. Cloned handles share one result. The first `take()` after completion consumes it. Cancellation, exit and timeout are distinct. Dropping the bus ends outstanding waits.

This Rust API uses a caller-driven clock. It adds no OS timer, hardware connection, general editor node or new .onm instruction.
