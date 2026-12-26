# ONM 10.8　並列処理と同期 / Concurrency and synchronization

## ブラウザで送信待ちを試す

ONMのHTMLファイルを開き、例から **pipeline** を選んで「実行」を押す。[配線図](../examples/pipeline.onm)には、生産者・消費者ノードと、同じ実行結果を読み取る同期モニター4個がある。入力は通常の f64 配列。単位は仮想ミリ秒で、パソコンの負荷やスレッド数には依存しない。

| 表示 | 初期値での結果 | 読み方 |
|---|---|---|
| 全件記録 | 0, 1, 2, 3, 4, 5 | 受付順を保って全件を記録 |
| 最新値 | 2, 5 | 3件ごとの最新サンプル |
| 通知の版 | 3, 6 | 1から始まる受付番号 |
| 待ち行列の長さ | 0, 1, 1, 2, 2, 2 | 受付直後に処理中の1件を除いた残数 |
| 送信待ち時間 | 0, 0, 0, 0, 0, 1 | 6件目だけ1 ms待つ |

**試し方**　生産者・消費者をクリックして設定を変更し、「適用」してから再実行する。

- 最新値の通知間隔を 0 にすると、最新値と版の配列が空になり、全件記録は維持される。
- 初期設定で送信待機期限だけを 0 にすると、6件目で TIMEOUT になる。正常出力は公開しない。期限を 1 に戻すと成功する。
- キュー容量を 3 にすると、この例では待ち時間がすべて 0 になる。

容量は 1～65,536 件、生成周期は 1～60,000 ms、記録処理時間と送信待機期限は 0～60,000 ms、通知間隔は 0～1,000,000 件。最初の送信は時刻0、次の送信は直前の受付から1周期後。消費者は1件ずつ処理する。空きができる時刻と送信が同時なら取り出しが先。期限ちょうどの受付は成功。通知が有効なら末尾も1回通知する。

同期モニターには生産者・消費者の出力を直接配線する。サブグラフ化するときは接続している全モニターを一緒に選ぶ。新ノードは .onm v2 の拡張。旧版は新ノードを読めない。配線図単体の実行ではCSVへの書き込みは発生しない。

## ネイティブ版で模擬収録を試す

展開先の Windows PowerShell で次を実行する。Linux では実行ファイルを ./linux-x86_64/onm-cli に置き換える。

```powershell
.\onm-cli.exe --trace daq stream examples/daq/synchronized.onm capture.csv 4 5000
.\onm-cli.exe daq stream examples/daq/synchronized.onm quiet.csv 4 5000 no-display
```

入力は[模擬収録の配線図](../examples/daq/synchronized.onm)。生産、CSV整形、最新値の表示を別々のスレッドで進める。容量4は未処理のフレーム数、5000は各フレームをキューに入れるときの実時間の待機期限（ms）。表示を止めても、ai0 の400点と di0 の200点を同じ順序で保存する。表示側は途中の版を読み飛ばす場合がある。版は空でないフレームごとに1つ増え、複数チャンネルの最新フレームを共有する。標準エラーの @latest は --trace 時の表示、標準出力は正常終了時の JSON。no-display 時の latest は null。

保存側は満杯時に上書きしない。期限切れ・取消・処理失敗で待機を解除し、作業スレッドの終了を待つ。CSV は最大8 MiBまでメモリで整形し、収録とグラフの成功後に新規ファイルとして書く。既存ファイルは上書きしない。途中までの記録を確認したい場合は従来の daq record を使う。連続ディスク収録や実機のリアルタイム動作は対象外。

## Rust API と対象範囲

[正式要求](requirements/operation-specs.md)と[検証シナリオ2](requirements/scenarios.md)に沿ったネイティブAPI。ブラウザ版で設定できるのは生産者・消費者と同期モニターの2ノード。

| 要求 | API | 失敗・終了時の扱い |
|---|---|---|
| SYN-004～008、013、014 | [channel::queue](../crates/onm-engine/src/channel.rs) | 型付き有界FIFO。所有者の close または破棄で全待機者を解除し、残りを破棄。借用側の破棄では閉じない。send_lossy だけが満杯時に最古の値を返して入れ替える。 |
| SYN-009 | channel::latest | 購読者ごとに最新の未読版を取得。閉鎖後は最後の未読版を最大1回読む。 |
| SYN-010～012 | [gates](../crates/onm-engine/src/gates.rs) | セマフォと資源ID別の排他はガードの破棄で解放。バリアの取消・期限切れは同じ世代全員に伝わる。 |
| SYN-015 | [task_group](../crates/onm-engine/src/task_group.rs) | エラー・パニックで兄弟タスクに取消通知。期限付き合流で完了・失敗・パニック・未終了IDを取得。未終了分は再合流できる。 |
| 生産・保存・表示 | [stream](../crates/onm-engine/src/stream.rs) | record、produce と取消トークン付きの各方式。表示コールバックが false を返すと表示だけを終了。 |

タスクごとに監視スレッドを1本使い、後始末が完了するまで追跡する。取消は協調式。ホストのコールバックは自身の入出力にも期限を設けて戻る必要がある。合流期限は外部処理の強制終了を保証しない。任意の保存コールバックで発生した副作用は自動で巻き戻らない。

## English quick start

Open the generated ONM HTML file, switch to EN, select **pipeline** and run. A bounded FIFO records six samples. The stream monitors report latest values [2, 5], versions [3, 6], queue depth and send waits. Set Preview every N samples to zero to detach the preview. With the original capacity and rates, a zero send timeout stops the sixth submission. A timeout of 1 ms succeeds. The graph uses a deterministic virtual clock and accepts ordinary f64 arrays.

For native threaded acquisition, run the two commands above with the appropriate executable. This virtual device produces 600 samples. The two final CSV files should be identical. Capacity counts pending frames and the timeout limits real waiting per send. Display may skip intermediate versions. The consumer stages up to 8 MiB of CSV in memory. Publication requires successful acquisition and graph execution and a new destination. The Rust APIs also provide versioned notifications, semaphores, reusable barriers, keyed exclusion, cooperative cancellation and bounded joins. External callbacks must return cooperatively. No physical device or hard real-time behavior is implied.
