# 11ET　配線の通過数と再生時刻 / Wire counts and replay times

```sh
onm-cli replay-transfers examples/transfers.json 2
```

[サンプル記録](../examples/transfers.json)を2倍速で表示するための時刻と、配線ごとの回数をJSONで返します。これは再生用データの計算です。文書の実行や機器の起動、実時間の待機は行いません。

- run_id は実行を区別する文字列です。incomplete が真なら欠落があります。記録にない線が実行されなかったとは判断できません。
- 同じグラフID・版、接続元、接続先、入力番号（0始まり）ごとに数えます。graph は必須で、メインの場合は null です。異なる呼び出し frame の通過数を合算します。
- at_ns は最初のイベントを0として倍率で割り、1ナノ秒未満を切り捨てます。例の結果は [0, 0, 500, 1000] です。同時刻は記録順です。元の events と同じ順に対応付けて使います。逆行、非正・非有限の倍率、範囲超過は拒否します。

The command computes a playback schedule and counts from [recorded events](../examples/transfers.json) at twice normal speed. It does not execute a graph, start hardware, or wait in real time. Missing observations in an incomplete trace cannot establish that an edge was unused.

Counts combine frames by graph ID and version, source, target and zero-based input slot. The graph field is required. Main uses null. Match times with the original events by position. Times are relative to the first event, divided by speed and rounded down to nanoseconds. Equal times retain their recorded order. Decreasing timestamps, nonpositive or nonfinite speeds, and overflow are errors.
