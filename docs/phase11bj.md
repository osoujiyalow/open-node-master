# 11BJ　ループ内の空き端子へ直接配線 / Wire into a loop

[wrap_loop](phase11ao.md) の「次の値」を For で囲み、回数 3、初期値 2 で試す。ループの中で加算の第 2 入力を右クリックして「配線を解除」し、親画面に戻る。

1. For の ＋ を押し、親の「しきい値」（4）の出力を押す。
2. 枠内の加算に現れる 2 番の丸い端子を押す。出力から端子までドラッグしてもよい。
3. 固定入力が追加され、加算までつながる。実行結果は 2 ＋ 4 × 3 で 14。取り消し 1 回で固定入力と内部の配線をまとめて戻せる。

While でも使える。通常の数値の加減乗除と大なり比較、真偽値の AND・OR、文字列の連結が対象。各反復で同じ値を渡す。すでに接続された端子は上書きしない。共有本体、循環する配線、型の不一致、親の同じ出力からの重複追加は拒否する。

Wrap **Next** in a For in **wrap_loop** with count 3 and initial value 2. Inside the loop, right-click the second input of the addition and disconnect it. Return to the parent, expand the For and wire **Threshold** (4) to the round input numbered 2 on the addition. Use two clicks or drag. The result is 14. One undo removes the new fixed input and its internal wire.

For and While support ordinary numeric arithmetic and greater-than, Boolean AND and OR, and text concatenation. The input stays constant across iterations. Occupied pins are preserved. Shared bodies, cycles, incompatible types and duplicate parent inputs are rejected.
