# 11DT　呼び出し単位の協調停止 / Cancel a single subgraph invocation

[SUB-010](requirements/operation-specs.md#sub-010制御された終了) · [停止と後始末の試験 / Tests](../crates/onm-engine/tests/cancel_invoke.rs)

Rust の invoke_subgraph_cancellable に呼び出し ID と専用の Arc<AtomicBool> を渡します。停止時はフラグを true にし、完了まで戻しません。同じ要求を繰り返しても、開始済みの順次領域の後始末は子から親へ各1回です。別の呼び出しには別のフラグを使います。

Give invoke_subgraph_cancellable a correlation ID and a fresh Arc<AtomicBool> for each call. Set it to true to request a stop and leave it set. Entered sequence regions finish cleanup once each, inner to outer. Other calls use independent flags.

- 入力と定義を検証後、処理開始前から停止を確認します。実行中の単一操作を強制中断しません。最後の操作での停止も確認し、未確定の出力は返しません。
- 取消理由は RunFailure.primary、後始末失敗は related に残ります。on_step は処理と同じスレッドで実行されます。パニックは停止要求として扱えません。
- Checks start after validation and continue through the final step. An active operation may finish. A cancelled call publishes no partial output.
- RunFailure retains cancellation as primary and cleanup failures as related diagnostics. The on_step callback is synchronous and must not panic.

この API はホストからの個別呼び出し用です。ブラウザーの強制終了では後始末を保証できません。

This API targets host invocations. Forced browser worker termination cannot guarantee cleanup.
