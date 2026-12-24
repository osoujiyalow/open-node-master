# 11EA　サブグラフの周期実行と実測 CSV / Measure periodic subgraph calls

[定義 / Definitions](../examples/typed_call.onm) · [計画 / Plan](../examples/timed_call.json) · [時刻の定義 / Timing rules](phase11dz.md)

```sh
onm-cli timing region examples/typed_call.onm examples/timed_call.json measured.csv
```

「計測」の版3に固定引数 8 を渡し、周期10 ms、位相2 msで20回実行します。各回に独立した実行領域を使います。メインは実行しません。最後の主出力は 16.0 で、反復回数と追加出力を含む JSON を標準出力に返します。

Run version 3 of 計測 twenty times with argument 8, a 10 ms period and 2 ms phase. Each call has an independent frame. Main stays idle. Standard output reports the number of iterations, final output 16.0 and final named exports as JSON.

| CSV | 内容 / Meaning |
|---|---|
| index | 0から始まる実行番号 / zero-based call index |
| target_ns, start_ns, finish_ns | 予定、実際の開始、終了 / target, observed start and finish |
| deadline_ns, overrun_ns | 期限、超過時間 / deadline and time past deadline |
| skipped | 次に進む際に飛ばす境界数 / grid starts bypassed after this call |

CSV は成功後に新規作成します。既存ファイルを上書きしません。計画上の位相と周期×回数の合計は60秒以内、結果 JSON は8 MiB以内です。実行時間は処理や OS の遅延で延びる場合があります。厳密な時刻保証の要求は拒否します。Rust の run_timed_subgraph は停止・失敗時に主診断だけを返し、後始末の追加診断は含みません。

The CSV is created only on success and never overwrites a file. The CLI limits phase plus period times count to 60 seconds and result JSON to 8 MiB. Work and OS scheduling can extend actual elapsed time. Strict timing guarantees are rejected. The Rust API returns only the primary diagnostic on failure or cancellation.
