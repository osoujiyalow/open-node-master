# 11AK　ビット集合 / Bit sets

[例題 bit_set](../examples/bit_set.onm) の入力は位置 [0, 2, 2]。右端の最下位ビットが位置 0 で、同じ位置を複数回指定しても結果は変わらない。

| 幅 / Width | 位置 / Positions | 結果 / Result |
|---:|---|---|
| 4 | [0, 2, 2] | 0101 |
| 8 | [0, 2, 2] | 00000101 |
| 4 | [] | 0000 |
| 4 | [4] | BIT_RANGE |

幅はノードに設定し、位置は u32 の 1 次元配列として接続する。幅 0 は無効。実装上の資源上限は 100 万ビットで、超過時は切り詰めずに停止する。

## English

Run `onm-cli run examples/bit_set.onm`. Positions count from the least significant bit on the right. The result keeps its width and leading zeros. Repeated positions have no additional effect. Widths above 64 bits have a shortened preview. The result retains every bit.

The width setting must be between 1 and 1,000,000 for execution. The document can retain an unfinished u32 width setting. Selection requires equal widths. Raw bit-set constants and subgraph parameters are not supported.
