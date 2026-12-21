# 11BA　型付き数値の収集 / Typed numeric collections

例題 [typed_collect](../examples/typed_collect.onm) では、符号なし 64 ビット整数を 1 ずつ増やし、最大値までの最後の 3 個を収集する。値は 18446744073709551613、18446744073709551614、18446744073709551615。開始番号が大きいため、例題を変更して 4 回以上反復するとオーバーフローする。

- 通常の数値と f64 は従来の数値配列を返す。整数と f32 は同じ型のベクトルを返す。64 ビット整数を浮動小数点数に変換しない。
- 回数 0 や全件不採用でも、実行前の型検査で決まった種類の空列になる。真偽値の採用条件と値の型は独立している。
- 条件付き収集の形式は [11AY](phase11ay.md) と同じ。文字列や真偽値を収集する機能は含まない。

The **typed_collect** example collects the final three consecutive u64 values. Increasing the example count beyond three overflows the counter. Integer and f32 samples retain their original type, including empty vectors. Ordinary numbers and f64 continue to produce numeric arrays. The graph format and existing public Plan and Program constructors remain unchanged.
