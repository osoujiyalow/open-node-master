# 11N　多次元配列 / Multidimensional arrays

[例題 tensor](../examples/tensor.onm) を選ぶか、`onm-cli run examples/tensor.onm` を実行する。[シナリオ 5](requirements/scenarios.md) の配列を補正用サブグラフに渡す。

| 操作 / Step | 結果 / Result |
|---|---|
| reshape | u8 [0, 1, 255, 3] → [[0, 1], [255, 3]] |
| nd_index [1, 0] | 255 |
| 255 + (−1) | i16(254) |
| ≥ 254 / ≥ 255 | true / false |

サブグラフの「要素」で添字を `["2","0"]` に変更すると、軸 0 の範囲エラーで後続の加算と比較は実行されない。元に戻し、呼出しの第2入力を外すと、読出し前に「補正」の不足を検出する。

## 形式 2 の表現 / Format v2

- `{"reshape":{"shape":["2","2"]}}` は数値ベクトルに形状を与える。最後の軸が最速で変化する。軸が 0 本の場合、形状積が u64 を超えた場合、要素数が一致しない場合はエラー。長さ 0 の軸は保持する。
- `{"nd_index":{"indices":[null,"1"]}}` は全行の列 1 を選び、形状 [2] の配列 [1,3] を得る。軸を残すと出力型が変わるため、例題で試す場合は出力を表示に直接つなぐ。軸長と添字には精度を保つため十進文字列を使用する。
- サブグラフの端子型は `{"tensor":{"dtype":"u8","rank":2}}`。要素型と次元数を検査する。形状付きの値は実行時に生成し、定数としては保存しない。

## English

Run the tensor example to pass a numeric array into a subgraph. Change the read indices to `["2","0"]` to get an axis 0 error before addition or comparison. Undo the edit and disconnect the offset to see the missing port ID before the first read.

Dimensions are unsigned 64-bit decimal strings. The last axis varies fastest. A zero extent preserves the empty shape, while a rank of zero, overflow or length mismatch fails. Supply one signed 64-bit decimal string per axis or use null to retain an axis. Selecting every axis gives a scalar. Partial results retain their axes in order. Connect a partial result directly to a display to inspect it. The new operations use numeric vectors and static axis settings. The subgraph signature records element type and rank.
