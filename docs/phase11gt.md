# 11GT　通常実行を一時停止して続行する / Pause and resume an ordinary run

JSPI に対応するブラウザーでは、配線図と操作パネルで通常実行中に左上の一時停止を押せます。「一時停止待ち…」の間は処理を継続します。実行側が確認点に着くと「一時停止中」に変わり、同じボタンで続行できます。待っている間に計算が完了することもあります。出力モニターも同じ実行 ID の状態を表示します。

実行中の計算を保留し、途中の値と反復位置を保ちます。各休止にはその実行で一度だけ使える番号を発行します。確定後の休止時間は通常実行の15秒の制限と内部の単調時計による計測から除きます。確認待ちと後始末の時間は制限に含めます。[停止](phase11cf.md)を押した場合は休止を解除して取消を優先します。

対象は単一ワーカーで動く通常実行です。位置や値の詳細を調べる場合はデバッグ実行を使います。JSPI 非対応時の通常実行、収録モニター、ファイル検証・保存・読込はこの操作の対象外です。外部時計や機器は停止しません。並列の実行枝をまとめて停止する試験は別に必要です。

## English

On browsers with JSPI, press Pause during an ordinary run. The status changes from Pausing to Paused when the worker reaches a checkpoint. Continue resumes the same computation with a single-use ticket. Stop takes precedence and releases a suspended worker for cancellation. The 15-second timeout and internal monotonic measurements exclude confirmed pauses. Waiting for a checkpoint and cleanup still count toward the deadline.

This covers a single worker. Debugging provides detailed position and value inspection. Acquisition monitoring, validation, file operations and non-JSPI runs are excluded. This control cannot freeze an external clock or a device.
