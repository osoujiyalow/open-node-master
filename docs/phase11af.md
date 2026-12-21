# 11AF　丸め・切り上げ・切り捨て / Rounding

[例題 rounding](../examples/rounding.onm) では、ちょうど中間の値を偶数に丸める。2.5 と 3.5 の末尾は同じ 5 でも、それぞれ 2 と 4 になる。負数でも同じ規則を使う。

| 入力 / Input | 偶数丸め / Nearest, ties to even | 切り上げ / Ceiling | 切り捨て / Floor |
|---:|---:|---:|---:|
| 2.5 | 2 | 3 | 2 |
| 3.5 | 4 | 4 | 3 |
| −2.5 | −2 | −2 | −3 |
| −1.2 | −1 | −1 | −2 |

切り上げは正の無限大方向、切り捨ては負の無限大方向。3 操作とも入力と出力は f64。整数型が必要な場合は丸めた後に型変換を接続する。

## English

Run `onm-cli run examples/rounding.onm`. Nearest rounding takes an exact tie to the even neighbor. Ceiling rounds toward positive infinity and floor toward negative infinity. All three operations take finite f64 inputs and keep the result in f64. Connect a separate conversion if you need an integer type.
