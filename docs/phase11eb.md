# 11EB　周期ログ / Timing CSV

プロジェクトツリーの「周期ログ」で [timing region の CSV](phase11ea.md) を開きます。取り込み時に列、反復番号、予定時刻、期限、超過時間と飛ばした周期数を検証します。グラフを変更・実行せず、ファイルは端末内で読み取ります。読み込みに失敗すると以前の集計も消えます。

- 開始間隔は隣り合う実測開始時刻の差です。偏差は開始間隔から設定周期を引いた値です。周期を飛ばした区間もそのまま集計します。
- 時間は ns です。最大絶対偏差は有効な区間がないとき「未計測」です。期限と同時の終了は超過に含めません。
- 最大10,000行を100件ずつ表示します。負の偏差は左、正は右、期限超過の行は薄い橙色です。棒の長さだけを近似し、表と集計は整数で計算します。

Open **Timing CSV** in the project tree and choose a timing region CSV. The viewer checks the header, row sequence, schedule, deadlines, overruns and skipped counts. Import is local. It neither edits nor runs the graph. An invalid file clears the old results.

Intervals are differences between adjacent starts. Jitter subtracts the configured period, including across skipped starts. All times are integer nanoseconds. One sample has no measurable jitter. Finishing exactly on deadline counts as on time. The table shows up to 10,000 samples in pages of 100. Negative jitter extends left, positive right. Late rows are highlighted. Only bar lengths use approximate values.
