# Phase 9 · 模擬計測 / Virtual DAQ

## 収録から配線図まで

1. 配布版の `ONM-Phase11DT.html` を開く。ソースから作る場合は `python3 editor/build.py` を実行して target 内の HTML を開く。
2. 上部の **DAQ** を押し、「アナログ入力 · 2 ch」のまま「模擬収録を実行」を選ぶ。1,000 Hz で各 128 標本を 128 ms の仮想時間で取得する。横軸は 0 から始まる標本番号。
3. 「収録結果を保存」で設定とデータを JSON に保存する。「配列をメインに挿入」はチャンネルごとに配列定数と表示ノードを追加する。メインで「実行」を押して値を確認する。「元に戻す」で一括撤回できる。
4. 出力期限切れの例を選ぶと、80 ms で開始し、100 ms の期限までに 4 点のうち 2 点だけが記録される。完了前に停止・解放し、配線図への挿入を禁止する。期限を 120 ms に変更すると全点が完了する。

配線図にはその時点の値と端子・単位・周波数のラベルを保存する。再実行時に自動収録は行わない。トリガ間の待機時間は配列に含めない。解析用に開始時刻が必要なら JSON も保存する。

## Quick start

Open **DAQ** in the offline editor, select analog input, then run the simulation. At 1 kHz each channel produces 128 samples in 128 ms of virtual time. Save the recording or insert a snapshot into Main. Run Main to inspect the arrays. Undo removes the insertion. Replaying a project never contacts a device. The chart shows sample indices. Trigger gaps are excluded from arrays. Keep the recording for start times.

## CLI

```sh
onm-cli daq capabilities
onm-cli daq simulate examples/daq/analog.json
onm-cli daq simulate examples/daq/digital.json
onm-cli daq simulate examples/daq/timeout.json
```

Windows では展開先の PowerShell から `.\onm-cli.exe`、Linux では `./linux-x86_64/onm-cli` を使う。最後の例は意図した異常終了。標準入力はファイル名に `-` を指定する。ブラウザーの詳細設定では hz と deadline_ms を専用の欄で指定する。

The CLI accepts a UTF-8 plan file or stdin via `-`. Normal runs return JSON on stdout. The last example intentionally exits with a failure code and preserves partial data on stdout. Check the exit code and status before processing. In the editor the rate and deadline are separate fields. A saved browser recording includes the input under `plan`.

| Example | 仮想端子と動作 / Behavior |
|---|---|
| analog | ai0 は振幅 5 V、32 点周期の正弦波。ai1 は −10 から +10 V のランプ / sine and ramp |
| continuous | 100 ms で停止。capacity を 99 にすると溢れを検出 / bounded continuous input |
| digital | di1, di0, di2 の順でビットを返す。5, 25 ms で開始し 10 ms の重複を無視 / retrigger |
| digital_out | do0, do1 に 0 または 1 を指定 / per-line output |
| counter | ci0 は初期値 0 から交互に変化する仮想信号の指定エッジを計数 / edge count |
| pulse | co0 は 8 点周期、先頭 3 点が高レベル / pulse train |
| timeout | ao0 は −10〜10 V。全列を開始前に検査 / validated analog output |

## 範囲と制約 / Scope

- mock0 専用。1 タスク内は同種の端子を重複なく指定する。タスクごとに独立し、機器間の同期や複数タスクの予約競合は扱わない。実機の時間精度や電圧精度を示すものではない。
- Internal virtual clock, 1–100,000 Hz, integer deadlines from 1 to 60,000 ms. Sample k (starting at 1) is available at k / hz seconds after each start. Completion time rounds up to whole milliseconds. No external clock routing. Repeat count excludes the first capture. Events must be sorted by ms. Only rising and falling triggers are supported.
- 各行は端子指定順。容量は最大 8,192 行。有限収録は再トリガ分を含めて最大 8,192 行。連続入力は期限で停止し window_end、次の 1 行が容量を超えたら overflow として停止する。連続出力や実時間ストリーミングは対象外。
- The Rust SDK exposes `daq::Task` for virtual runs. Check the wait status before using data. The convenience method run handles stop and release. `daq::Point` accepts either an in-memory value or a host-provided DeviceAdapter for on-demand I/O. A separate device grant is required. The host is responsible for device-specific limits and interlocks.
- `instrument::Instrument` はホストで設定済みのシリアルまたは TCP ストリーム用。送信ごとに明示許可が必要。UTF-8 本文は最大 1,024 バイト、LF 付き応答は最大 4,096 バイト。通信異常後は再接続する。ホストで読み書きの期限を設定する。試験対象は模擬ポートとローカル TCP。ブラウザーと CLI から実機は選択できない。機種別ドライバーと実機安全検証は未実施。
