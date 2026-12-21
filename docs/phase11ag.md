# 11AG　乱数列の再現 / Reproducing a random sequence

[例題 random_uniform](../examples/random_uniform.onm) は、シード 0 から一様擬似乱数を生成し、次の値を 2 通りの方法で求める。

1. 最初のノードは約 0.88331 を返す。追加出力端子 state を次の乱数ノードにつなぐと約 0.43153 が得られる。
2. 再開用ノードに、最初の計算後の状態 `11400714819323198485` を指定する。ここから再開しても同じ 2 番目の値になる。
3. 再開用ノードの状態だけを 0 にすると、最初の値から始まり、一致判定は false に変わる。

状態は配線で明示的に渡す。シードを変えずに再実行すると同じ結果になる。出力は 0 以上 1 未満。状態は方式、版、十進文字列の u64 を組にして保持し、方式や版が異なる場合は再開を拒否する。シミュレーション用であり、暗号用途には使用しない。

## English

Run `onm-cli run examples/random_uniform.onm`. From seed zero the first sample is approximately 0.88331. The second sample is approximately 0.43153 whether the state arrives from the first node or the saved state in the example. A fixed seed restarts the sequence on each run.

The simulation generator uses SplitMix64 version 1. Each step advances the 64-bit state, mixes it, then scales the upper 53 bits by 2⁻⁵³. The state port returns the advanced state as a decimal string together with the method and version. This avoids rounding in the editor. Use this generator only for simulation.

今回のエディターでは、乱数状態をサブグラフの引数やループの反復状態にする機能は未対応。グラフでは state 端子から別の乱数ノードに接続する。長い系列の再現性は Rust API で試験する。

The editor supports direct state connections between draws. Passing a generator state as a subgraph parameter or carrying it through a loop is not supported yet. The long-sequence test uses the Rust API.
