# 11AD　商と余り、符号反転、絶対値、逆数 / Integer division and unary operations

[例題 div_rem](../examples/div_rem.onm) の −7 と 3 を使い、丸め方式を変えて実行する。主出力が商、追加出力端子 remainder が余り。どちらの方式でも「除数 × 商 ＋ 余り」は元の −7 に戻る。

| 方式 / Rounding | 商 / Quotient | 余り / Remainder |
|---|---:|---:|
| ゼロ方向 / Toward zero | −2 | −1 |
| 床 / Floor | −3 | 2 |

除数 0 や整数範囲を超える商では両方の出力を停止する。符号反転と絶対値は元の型を維持するので、符号付き整数の最小値はどちらもエラー。例題の −7 はどちらも 7 になり、−4 の逆数は −0.25 になる。

## English

Run `onm-cli run examples/div_rem.onm`. The quotient defaults to truncation toward zero. Choose floor in the editor to round toward negative infinity. A compatible integer type is required for both results. A zero divisor or an unrepresentable quotient stops the operation.

Negation accepts signed integers and floating-point values. Absolute value also accepts unsigned integers. Both preserve the input type. Reciprocal requires f64 and rejects either sign of zero as well as non-finite results.

実数の −0 と ＋0 は符号を区別して保存する。符号反転に −0 を入力すると ＋0 となり、逆に ＋0 は −0 になる。絶対値はどちらも ＋0 になる。

The editor preserves negative zero when saving numeric constants. Negation flips the sign of zero. Absolute value always returns positive zero for either sign.
