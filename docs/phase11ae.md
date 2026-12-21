# 11AE　実数関数 / Real functions

[例題 real_math](../examples/real_math.onm) で 2 の 3 乗を底 2 の対数に渡すと 3 に戻る。対数の 2 番目の入力端子を右クリックし「配線を解除」を選ぶと、自然対数になり ln(8) ≈ 2.07944 が得られる。

すべての入力と出力は f64。角度の単位はラジアンで、π/4 の正接は約 1。逆三角関数は設定欄で asin、acos、atan から選ぶ。入力 1 ではそれぞれ π/2、0、π/4 になる。

- 負数の平方根、0 の 0 乗、負の底に対する非整数乗は DOMAIN で停止する。
- 対数の引数と底は正の値に限り、底 1 は使えない。
- asin と acos は −1 以上 1 以下の入力を受け付ける。範囲外の入力を端点に丸めない。

## English

Run `onm-cli run examples/real_math.onm`. The example computes 2³ and takes its base-2 logarithm. Disconnect the second input of the logarithm to get the natural logarithm of 8 instead. All inputs and outputs use f64. Angles are in radians.

The inverse function selector offers asin, acos and atan. Only atan accepts finite arguments outside [−1, 1]. Invalid domains and non-finite results stop execution. A finite tangent close to a pole remains unmodified.
