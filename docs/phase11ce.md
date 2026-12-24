# 11CE　ループを取り消したときの後始末 / Cleanup on cancellation

## 日本語

Rust の `run_project_cancellable` に実行ごとに新しい `Arc<AtomicBool>` を渡します。別スレッドまたは実行履歴の通知先でフラグを true にすると、次の確認点で通常処理を止めます。処理中のノードや並列バッチは完了を待ちます。通知は呼び出し側のスレッドで履歴順に届きます。

開始済みの順次領域は内側から一度ずつ後始末を行います。後始末中に初めて取り消した場合も、元の処理が成功していれば CANCELLED と後始末の失敗を両方残します。通常処理が既に失敗した場合はその原因を優先します。途中の出力は返しません。デバッガ切断とブラウザーの強制終了は対象外です。

## English

Pass a fresh `Arc<AtomicBool>` per run to `run_project_cancellable`. Set it from another thread or from the trace callback. The caller receives committed measurements in order. An active node or parallel batch finishes before cancellation takes effect.

Entered sequences clean up once each, innermost first. If ordinary work succeeded, even a request during cleanup retains CANCELLED with secondary cleanup failures. Earlier ordinary failures stay primary. No partial outputs are returned. Debug disconnects and forced browser termination are outside this API.

`cargo test -p onm-engine --locked --test cancel`
