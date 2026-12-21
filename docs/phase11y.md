# 11Y　論理演算とビット演算 / Boolean and bitwise operations

[例題 logic](../examples/logic.onm) を開くか、`onm-cli run examples/logic.onm` を実行する。

真偽値 A は true、B は false。論理積は false、論理和と排他的論理和は true、A の否定は false になる。B を true に変更すると論理積は true に、排他的論理和は false に変わる。両入力がそろってから計算するため、片方だけで結果が決まる場合も他方のエラーが伝わる。

整数の演算では型幅と符号を維持する。例題はすべて u8 を使い、下位 4 ビットを取り出すビット積、下位 4 ビットだけを反転する XOR、全ビットの反転を比較する。

| 演算 / Operation | 入力 / Input (hex) | 出力 / Output (hex) | 十進 / Decimal |
|---|---|---|---|
| Bit AND | AC, 0F | 0C | 12 |
| Bit XOR | AA, 0F | A5 | 165 |
| Bit NOT | 01 | FE | 254 |

## English

Run the example with A true and B false. AND and NOT A return false. OR and XOR return true. Set B to true to see AND and XOR change. Both operands must arrive, so an upstream failure on either side propagates.

The mask 0F keeps the low four bits with AND and flips them with XOR. NOT flips every bit within the original width, including the sign bit for signed integers. Binary bit operations require matching integer types. Boolean nodes reject numbers, including 0 and 1.

警告だけの診断結果は Rust API で失敗状態を取り出して検証する。グラフ上でエラー構造体を分解する機能は未実装。

The warning-only case uses the Rust diagnostics API. Extracting a failure flag from an error record inside a graph remains pending.
