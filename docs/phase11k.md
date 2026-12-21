# 11K　同期収録 / Synchronized capture

[受入シナリオ 1](requirements/scenarios.md) の模擬計測。画面下部で **同期収録** を開き、計画例を選んで **模擬計測を実行** を押す。接続先は仮想機器 mock0 のみ。時刻は開始からの仮想ミリ秒で、PC の処理時間は含まない。

| 計画 / Example | 操作と結果 / Expected result |
|---|---|
| [paired](../examples/sync/paired.json) | 画像は 20 ms に到着。完了通知を待ち 50 ms に 1 回確定。Image at 20 ms, one commit at 50 ms. |
| [timeout](../examples/sync/timeout.json) | 80 ms で出力開始。100 ms で 4 標本中 2 標本まで生成し期限切れ。Two of four samples generated before the output deadline. |
| [missing](../examples/sync/missing.json) | 出力完了後も画像が来ず未確定。Output complete, missing image, no commit. |
| [cancelled](../examples/sync/cancelled.json) | 25 ms で中止して停止・解放。Cancel at 25 ms, stop and release. |
| [retrigger](../examples/sync/retrigger.json) | 5、50 ms に開始。遅れた重複通知を無視し 46、90 ms に確定。Two commits, one duplicate notice ignored. |

## CLI

```sh
onm-cli daq sync examples/sync/paired.json
onm-cli daq sync examples/sync/timeout.json
```

CLI は処理開始後の失敗でも JSON 報告を標準出力に返し、失敗時は終了コードを非ゼロにする。計画が不正な場合は開始前に拒否する。

- 出力列を受け付けた時点では未生成。各トリガで世代が 1 から順に増える。出力完了通知と同じ世代の画像が揃ったときだけ結果を確定する。世代ごとの明示通知に対応しない計画は拒否する。
- 期限はトリガ待ちを含む。期限切れの段階は trigger、output、notification、image のいずれか。後の世代が失敗しても確定済みの結果は残る。
- 画像連番は 0 も有効。7 から 10 に進むと欠番数は 2。逆順時は欠番 0。CLI の連番と欠番数は 64 ビット精度を保つため十進文字列で出力する。
- 計画の最上位で `fail_stop` や `fail_release` を true にすると停止応答や解放の失敗を試せる。停止失敗後も解放を試し、最初の原因を primary、後続の失敗を related に残す。
- 画面・CLI の入力は UTF-8 JSON で 512 KiB まで。画像は 8 ビットのグレースケール。画面のプレビューは各画像の先頭 64 画素と出力の先頭 64 行まで。実機、画像ファイル、外部ネットワークは使用しない。

## English

Open **Sync capture**, choose a preset and click **Run simulation**. All times use a virtual clock. The plan targets mock0 only. Accepting the output buffer generates no samples. Each accepted trigger starts a new generation. Only a matching image and explicit completion notice can commit that generation. Invalid plans are rejected before starting.

Timeout covers the entire wait, including the trigger. It identifies the missing step. Earlier commits survive a later failure. Set top-level `fail_stop` or `fail_release` to true to inject cleanup faults. Release is attempted even when stop fails. The first cause stays in primary and later failures appear in related. The CLI prints a report for runtime failures and exits with a nonzero code.

The UI and CLI accept UTF-8 JSON up to 512 KiB. Frame numbers and gap counts are decimal strings in the report to avoid loss of 64-bit precision. The UI previews the first 64 grayscale pixels and 64 output rows per commit. No device driver, image file or network access is involved.
