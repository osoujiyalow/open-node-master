# ONM 10.9　周期実行とジッター / Periodic execution and jitter

## 最初の実験

ONMのHTMLファイルの例から **timing** を選んで実行する。[配線図](../examples/timing/timing.onm)の「周期実行」をクリックし、待機方式を「相対待機」に変更して「適用」し、再実行する。入力は各反復の処理時間を表す配列。配線図の単位は **µs**。表は読みやすいように ms へ換算した。

周期10 ms、初回開始3 ms、処理時間が順に2、3、15、10、0 msの場合、仮想時計の結果は次のようになる。

| 観測項目 | 周期境界待機 | 相対待機 |
|---|---|---|
| 開始時刻 (ms) | 3, 10, 20, 40, 50 | 3, 15, 28, 53, 73 |
| 隣接開始間隔 (ms) | 7, 10, 20, 10 | 12, 13, 25, 20 |
| 周期偏差 (ms) | −3, 0, 10, 0 | 2, 3, 15, 10 |
| 最大絶対偏差 (ms) | 10 | 15 |
| 超過時間 (ms) | 0, 0, 5, 0, 0 | 0, 0, 5, 0, 0 |
| 処理中に飛ばした境界数 | 0, 0, 1, 0, 0 | すべて0 |

**周期境界待機**では共通の起点0から周期ごとの境界に合わせる。最初の7 msは、3 msから次の10 ms境界までの時間。3回目は20 msに開始し35 msに完了するため、30 msの境界を飛ばし、40 msに再開する。4回目は50 msに完了し、その時点で次を開始する。過去の境界へ追いつくために反復を連続実行することはない。

**相対待機**では処理完了から指定時間を待つため、開始間隔には処理時間も含まれる。超過時間は処理時間が設定周期を超えた分。境界待機では処理完了が開始直後の次の境界を超えた分になる。偏差と超過時間は別の値である。

**時間モニター**は周期実行の出力に直接配線する。1回の実行結果から観測項目を選べる。開始が2点未満なら間隔、偏差、最大絶対偏差は空配列。サブグラフ化の際は接続中の時間モニターも一緒に選択する。入力は通常の数値配列で最大100,000件。周期は1～60,000,000 µs、開始オフセットと各処理時間は0～60,000,000 µsの整数。新ノードは .onm v2 の拡張で、旧版は読み込めない。配線図では仮想時間だけを進め、画面を待機で止めない。

## ネイティブ版で実測する

配布ZIPを展開し、Windows PowerShell で以下を実行する。Linux は実行ファイルを ./linux-x86_64/onm-cli に置き換える。

```powershell
.\onm-cli.exe timing run examples/timing/parallel.json measured.csv
.\onm-cli.exe timing analyze 10000000 examples/timing/starts.json
```

1行目は[並列計画](../examples/timing/parallel.json)の2本を別スレッドで動かす。全スレッドの準備が整ってから共通の単調時計を開始する。各処理時間は取消可能な待機で模擬し、実際の開始・完了・期限を整数ナノ秒で記録する。CSV化は合流後に行い、既存のファイルを上書きしない。**tools/timing-view.html** を開いて「実測CSVを開く」から measured.csv を選ぶと、ループ別のグラフと数値をミリ秒で比較できる。横軸は各ループの0始まりの反復番号。データは端末内で処理する。

2行目はすでに記録した[開始時刻列](../examples/timing/starts.json)を解析する。指定周期と入力の単位は ns。入力順を保ち、逆行した区間だけを null とする。例の開始列は ms 換算で 0, 10, 9, 20。開始間隔は 10, null, 11、偏差は 0, null, 1。有効な区間がない場合、最大絶対偏差も null になる。外部の時刻列は同じ単調時計で採取したものを使用する。

### CSV と計画ファイル

- id はループ識別子、iteration は0始まりの反復番号。行は計画順、各ループ内は反復順。
- start_ns、finish_ns、deadline_ns は共通起点からの開始・完了・処理期限。interval_ns は前回の開始との差、jitter_ns はその差から設定周期を引いた符号付き偏差。最初の行はどちらも空欄。
- overrun_ns は完了時刻が期限を過ぎた時間。skipped は処理中に通過して再利用できなかった境界数。OSの起床遅れは実測間隔と偏差に反映される。
- 計画は1～16本、各1～10,000回。各ループの開始オフセットと全反復の処理時間・設定周期を合計した見積もりは60秒以内。CSV上限は8 MiB。実際の所要時間は環境に依存する。

### 実装範囲

[時計](../crates/onm-engine/src/clock.rs)は単調時計とUTCを分離する。時計の再起動や異なる時計間の差分を拒否し、再待機では絶対期限を再利用する。UTCの現在時刻取得はネイティブ版のみ。地域別の日付書式変換（TIM-006）は今回の対象外。

[並列ループ](../crates/onm-engine/src/periodic.rs)の run_with では実処理をコールバックに指定できる。取消と失敗は他の待機を解除し、後始末と合流を待つ。外部コールバックは自身でも取消を確認し、入出力の待機時間を制限する必要がある。[解析](../crates/onm-engine/src/timing.rs)は有効区間を対象に最大絶対偏差を計算する。ns は保存単位であり、OSの起床精度を保証しない。機器の標本クロックは別に扱う。

## English quick start

Open the generated ONM HTML file, switch to EN, select **timing**, and run. Select Periodic loop, change the wait mode and apply. The graph uses virtual microseconds. Relative waits start at completion. Boundary waits align to a common grid and skip missed ticks. Exact finishes on a boundary need no extra wait. A timing monitor must connect directly to its periodic loop. Jitter is the signed interval minus the target period. Fewer than two starts yield no jitter measurement.

The first command above runs two native threads with a shared monotonic epoch and interruptible simulated work. Open tools/timing-view.html and choose the resulting CSV to compare measured timings. All CSV times are integer nanoseconds, displayed in milliseconds by the viewer. The second command analyzes a JSON array of monotonic start times in nanoseconds. A reversed pair is null without invalidating the next interval. The native API also supports custom callbacks with cooperative cancellation. OS scheduling can delay wakeup. Device sample clocks and software timing must be measured separately.
