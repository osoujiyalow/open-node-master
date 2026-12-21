# 11AH　複素数の合成と分離 / Complex numbers

[例題 complex](../examples/complex.onm) では、実部 3 と虚部 −4 を合成して 3 − 4i を作る。分離ノードの主出力は実部の 3。追加出力端子 imaginary に虚部の −4 が出る。

- 両方の入力が f32 なら各成分を f32 で保持し、どちらかが f64 なら両方を f64 にそろえる。
- 整数は浮動小数点型へ変換してから接続する。拡張精度の指定はエラーにする。
- プロジェクトの定数は有限値に限る。Rust API で非有限値を受け取る場合は成分ごとに保持する。複素数を直接サブグラフの引数にする機能は未対応。

## English

Run `onm-cli run examples/complex.onm`. Connect the primary output of the split node to read the real component, and the imaginary port to read the imaginary component. Two f32 inputs stay in f32. A mixed pair uses f64. Signed zero is preserved.

The Rust functions `make_complex` and `split_complex` keep the components independent even if one is non-finite. The project format continues to reject non-finite literals and does not accept raw complex constants.
