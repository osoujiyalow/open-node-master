# Phase 9.5 · 配線図からの模擬収録 / Virtual acquisition in Main

## 2 秒で試す

1. `ONM-Phase11AR.html` を開き、左上の例から **synchronized** を選択する。
2. 「実行」を押すと、電圧 ai0 は 200 Hz、デジタル di0 は 100 Hz で同時に収録を開始する。右下のモニターに、タスク番号、名前、端子、点数、単位が出る。各波形は独立して縦軸を調整し、横軸は共通の経過時間で表示する。
3. 2 秒分の収録後、配列サイズの計算結果 samples は 400。電圧 400 点とデジタル 200 点を「CSV ↓」で保存できる。「停止」した場合は受け取り済みの部分だけを保存できる。次の実行やプロジェクトの切り替え前に保存する。
4. 新規に作るには、左の「計測」から「模擬収録」を押すか、上の DAQ を開く。設定例を選んで「模擬収録を実行」し、「収録ノードを配置」を押す。各チャンネルに収録ノードと表示ノードが追加される。「配列をメインに挿入」を選ぶと、[フェーズ9](phase9.md) の固定データを使える。
5. 収録ノードを選ぶと、設定欄で plan と channel を編集できる。例えば plan.hz を変更して「適用」を押す。同名のタスクに属するノードで設定を共有する。channel は端子リストの 0 始まりの位置。配線図を保存すると設定を保持し、次回の実行で再収録する。

## Try it

Choose **synchronized** in the offline editor. Run to capture two seconds of virtual voltage and digital data. The monitor uses a common time axis and independent vertical scales. Download CSV before the next run. Stopping preserves received rows as a partial recording. To add a new source, open DAQ, run a simulation and select **Place DAQ nodes**. Connect the output array to Size, Sum or another compatible node. Save the diagram to preserve the plan. A check or an open operation never starts acquisition.

## CLI

```sh
onm-cli check examples/daq/synchronized.onm
onm-cli run examples/daq/synchronized.onm
onm-cli daq record examples/daq/synchronized.onm capture.csv
```

Windows の PowerShell では `.\onm-cli.exe`、Linux では `./linux-x86_64/onm-cli` を使う。record は計画検査後にファイルを新規作成し、25 ms の仮想時間ごとにチャンネル別の値を書き出してフラッシュする。出力先が存在すると失敗する。終了コードが 0 以外なら、CSV が存在しても部分記録として扱う。ブラウザーはメモリに順次追記し、ボタンでダウンロードする。

The native CLI advances virtual time without sleeping. Record opens a new file and flushes each frame. Check the exit code before using the file. A failed or interrupted run can leave partial rows. The browser paces worker updates approximately to wall time and buffers CSV in memory. No hard real-time guarantee or physical output is provided.

| CSV | Meaning |
|---|---|
| task | 実行内のタスク番号 / zero-based task number |
| channel | 仮想端子 / virtual channel |
| index | チャンネル内の標本番号 / zero-based sample index |
| time_ms | 共通開始からの時刻 / milliseconds from the common origin, including trigger gaps |
| value | 標本値 / sample value |
| unit | V, bit, count |

複数タスクの行はブロック単位で交互に出力する。時間で重ねる場合は time_ms を使う。各開始から 1 周期後が最初の標本になる。

## 実行範囲 / Execution boundaries

- `.onm` v2 のメイン限定。入力や先行ノードを持たない acquire が対象。同一名と同一設定のタスクは 1 回の収録を共有し、別タスクの端子競合や同じチャンネルの重複は実行前に拒否する。1 端子を複数箇所で使う場合は出力を分岐する。
- メインの全収録が完了するか、連続収録の指定時間に達してから、配列を通常の演算へ渡す。期限切れ、容量超過、記録エラーで後続の計算を中止する。各タスクは最大 8,192 行、最長 60 秒。無期限収録や演算途中の再収録には未対応。
- The CLI and regular editor Run resolve virtual sources before evaluating the pure graph. Subgraphs, plugins, the step debugger and MCP cannot execute these sources. The browser Stop button terminates the isolated virtual worker. CSV is separate from the saved project.
- 実機用 Rust API は信頼されたホストが提供する `InputStream` と `DeviceAdapter::capture`。読み取り許可と期限をブロックの前後で検査し、最大 256 点ずつ受信する。通信の待ち時間はドライバー側で制限する。初期化や受け取りの失敗時にも終了処理を呼び出す。試験は模擬ドライバーのみ。実機用ドライバーは同梱せず、配線図では mock0 だけを許可する。
