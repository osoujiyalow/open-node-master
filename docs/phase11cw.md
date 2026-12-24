# 11CW　波形の時刻軸と欠測表示 / Timed waveforms and gaps (UI-013)

操作パネルで `waveform` を実行し、開始を 10 秒、間隔を 0.5 秒にして「時刻軸を適用」を押します。左右キーで標本を移動し、Home と End で 10 秒と 17.5 秒を確認できます。初期値の 0 秒・1 秒は表示用の仮定です。機器の収録設定や保存データは変わりません。

有限な開始時刻と正の有限な間隔を十進整数にそろえ、添字から時刻を計算します。各入力値をブラウザーが数値化した後の最短十進表現を使います。長い目盛りは省略表示し、選択した標本の時刻は下に全桁表示します。

空列には軸だけを描きます。描画時の非有限値は欠測扱いで、前後を線で結びません。単独の標本は点で示します。長い波形は最大 1024 区間で極値を残し、連続した有効区間が 2050 件を超える場合は一部を省略して通知します。カーソルは全標本を参照できます。非有限値を保存する形式は追加していません。

Run `waveform` on the front panel. Set Start to 10 seconds and Interval to 0.5 seconds and apply. Use arrows to inspect samples or Home and End for 10 and 17.5 seconds. The defaults of 0 and 1 second are display assumptions. The controls do not change acquisition or project data.

The time axis uses the shortest decimal representations of the browser's finite numeric inputs and computes each offset in integer units. The interval must be positive. The readout shows the full time of the selected sample even when a tick is abbreviated.

Empty arrays show axes only. Nonfinite values break the trace. Isolated samples appear as dots. The preview keeps extrema in up to 1024 buckets. Above 2050 finite runs a notice flags omitted runs. All samples remain inspectable. The file format still excludes nonfinite values.

## 検証 / Verification

`python3 editor/test_wave_time.py` and `python3 editor/test_workbench.py` cover both languages, in-memory gaps, nanosecond offsets, peak preservation, keyboard navigation and invalid settings.
