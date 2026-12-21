# 11AJ　固定小数点 / Fixed-point numbers

[例題 fixed_point](../examples/fixed_point.onm) で小数部を 2 ビットにすると、整数の原値を 4 で割った数が表示される。

| 原値の型 / Raw type | 原値 / Raw | 小数部ビット数 / Fraction bits | 値 / Value |
|---|---:|---:|---:|
| i8 | −5 | 2 | −1.25 |
| u8 | 255 | 2 | 63.75 |
| i8 | −5 | 0 | −5 |

小数部ビット数 f はノードの設定で、0 以上かつ原値の幅未満。原値の型、符号、ビット幅を維持し、原値を 2 の f 乗で割った十進表記を整数演算で求める。桁あふれ時に折り返さない。

## English

Run `onm-cli run examples/fixed_point.onm`. Connect a signed or unsigned integer of width 8, 16, 32 or 64. The fixed-point result keeps its raw integer, type and fraction-bit count. Its decimal representation is exact even when the raw value exceeds the range of consecutive integers representable by f64.

The fraction-bit setting must be less than the input width. Select accepts matching fixed-point types. Raw fixed-point constants and subgraph parameters are not supported.
