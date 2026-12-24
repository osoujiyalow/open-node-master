# 11DZ　位相を維持する周期実行 / Phase-aligned periodic regions

[CTL-013](requirements/operation-specs.md#ctl-013タイミング指定領域) · [実装 / Implementation](../crates/onm-engine/src/timed_region.rs) · [試験 / Tests](../crates/onm-engine/tests/timed_region.rs)

ネイティブ Rust の timed_region::run_region は起点からの位相と周期を固定して処理を順に呼び出します。周期10 ms、位相2 msの場合、開始予定は2、12、22、32 msです。初回が25 msに終了すると、期限12 msを13 ms超えたと記録し、12、22 msを飛ばして32 msに進みます。

- 周期は1～60,000,000 µs。位相は0以上、周期未満。回数は1～10,000回です。
- 予定、実際の開始と終了、期限、超過時間は単調時計の起点からの時刻または期間を ns で記録します。期限ちょうどに終了すれば超過なしです。遅れた場合は終了より後の最初の境界へ進みます。
- 待機中は取消可能です。実行中の処理は協調停止が必要です。失敗や取消があれば部分結果は返しません。OS の起床精度は保証できないため、厳密保証の指定は実行前に拒否します。

Native Rust run_region schedules serial callbacks against one monotonic origin. A 10 ms period and 2 ms phase target 2, 12, 22 and 32 ms. If the first callback finishes at 25 ms, it misses its 12 ms deadline by 13 ms and skips two starts. The next target is 32 ms.

Periods range from 1 to 60,000,000 µs. Phase starts at zero and must be less than one period. Supply 1 to 10,000 iterations. Times and overruns use nanoseconds. An exact deadline is on time. An overrun advances to a strictly future boundary. Cancellation interrupts waits and active work must cooperate. Errors discard partial traces. Strict guarantees are unsupported and rejected before dispatch.
