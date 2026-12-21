# 11Z　ビットシフト・回転・抽出 / Shift, rotate and extract

[例題 bits](../examples/bits.onm) を実行する。129 を 8 ビットで表すと 10000001。左へ 1 ビット移動すると先頭の 1 が消え、右へ 1 ビット回転すると末尾の 1 が先頭へ戻る。方向を変更して再実行すると結果を比較できる。

| 操作 / Operation | 入力 / Input | 出力 / Output |
|---|---|---|
| 左シフト / Shift left | 10000001 | 00000010 (2) |
| 右シフト / Shift right | 10000001 | 01000000 (64) |
| 右回転 / Rotate right | 10000001 | 11000000 (192) |
| 左回転 / Rotate left | 10000001 | 00000011 (3) |
| 抽出 / Extract p=2, n=3 | 10110110 | 00000101 (5) |

対象は符号なし整数。移動量、開始位置、長さには u64 を使う。最下位が位置 0。幅以上のシフト、長さ 0、幅を越える抽出は BIT_RANGE で停止する。回転量は幅で割った余りを使う。例題では移動量 k を共有するので、k を 8 に設定するとシフト側が失敗する。

## English

Run `onm-cli run examples/bits.onm` for the left shift, right rotation and extraction. In the editor, change direction to compare the other two rows. Shifts discard bits and fill with zeros. Rotations wrap around, so rotating an 8-bit value by 8 leaves it unchanged. The example shares the count between both nodes, and shifting by 8 fails.

Use an unsigned input and u64 counts. Extraction counts from the least significant bit at position 0. It right-aligns a nonempty field within the input width and keeps the original type.
