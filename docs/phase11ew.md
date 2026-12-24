# 11EW　デバッグした配線をその場で再生 / Replay debugger transfers

デバッグを一時停止したときや実行後に、ツリーの「配線再生」を開きます。開いた時点で画面に届いていた記録を使います。実行を再開したら、開き直すと新しい記録になります。「記録を保存」で[CLIでも再生できるJSON](phase11et.md)を保存できます。外部ファイルを選んだ場合は「デバッグ記録に戻る」で元の記録に戻ります。

- ノード実行直前に受け取った入力を端子ごとに数えます。順序だけの依存関係、値、表示ラベルは含みません。ファイルにはグラフやノードの識別子が残ります。
- 表示時刻はブラウザーの単調時計を使い、操作待ちの一時停止を除きます。デバッガーの処理時間を含み、機器の計測時刻とは異なります。
- 一時停止、中止、失敗、記録上限の場合は不完全な記録として扱います。最大5万件で、8 MiBの枠からヘッダー用4096バイトと表示用に各件64バイトを確保し、収まる先頭部分を保持します。記録終了後も計算は続きます。

Open Replay wires during a pause or after debugging. The snapshot includes messages received when the dialog opened. Reopen to refresh. Save events exports [CLI-compatible JSON](phase11et.md). Choose Debugger snapshot after inspecting an external file to return to the original recording.

Each connected input is observed before node execution. Order dependencies, payloads and labels are excluded. Graph and node IDs remain in the file. Browser monotonic time excludes user pauses and includes debugger overhead. Paused, cancelled, failed and truncated runs are marked incomplete. Recording keeps a prefix of up to 50,000 events within 8 MiB, reserving 4,096 bytes for headers and 64 per event for replay. Reaching the limit leaves computation running.
