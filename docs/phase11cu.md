# 11CU　模擬収録の表示件数 / Live chart history (UI-014)

「synchronized」を実行し、収録画面で表示件数を 3 に変更します。各タスク・チャンネルの直近 3 点が到着順に残り、終了後の CSV には全 600 件が残ります。途中停止時は受信済みの範囲です。

初期値は 8192 点です。1 ～ 4294967295 の整数を入力し、フォーカスを移して確定します。縮小で外れた点は拡大しても戻りません。無効な入力では設定と履歴を維持します。設定はプロジェクトに保存しません。表示制限は CSV 用メモリの上限にはなりません。

Run synchronized and change the chart capacity to 3. Each task/channel keeps its last three arrivals. A complete run still exports 600 CSV records. Stopping early exports received data only.

Enter a decimal integer from 1 through 4294967295 (default 8192) and leave the field to apply. Growing the buffer cannot recover evicted samples. Invalid input preserves the previous setting and samples. This session setting does not change the project or cap CSV memory.

## 検証 / Verification

After building the editor, run `python3 editor/test_history_chart.py`. 日英の入力、極値、系列の分離、縮小・拡大、模擬収録と CSV を検証します。Checks both languages, extremes, isolated traces, resizing and a full simulated acquisition with CSV export.
