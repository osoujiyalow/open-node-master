# 11AQ　枠から固定入力を追加 / Add a fixed input

[wrap_loop](phase11ao.md) の「次の値」を For で囲み、回数を 3、初期値を 2 にする。ループを展開した状態で「しきい値」(limit、値 4) の出力から枠の「＋ 固定入力」へ配線する。

1. 新しい入力は反復のたびに同じ値 4 を渡す。本体の演算はまだ変わらないので、実行すると 5 のまま。
2. 枠内の「次の値」を開き、加算の第 2 入力を one から新しい limit 端子へつなぎ替える。結果は 2 ＋ 4 × 3 で 14 になる。

While にも同じ手順で追加できる。対象は数値、真偽値、文字列、数値配列。すでに接続した出力やループの下流からの入力、複数箇所で共有する本体への追加は拒否する。型とグラフ全体の整合性は検査で確認する。配列を要素ごとに取り出す操作は含まない。

Wrap Next in a For loop with count 3 and initial value 2. Wire Threshold (limit, value 4) to **+ Fixed input** on the expanded frame. The result stays 5 until you open Next and replace the increment one with the new limit parameter. The result becomes 14.

For and While accept numbers, Booleans, text and numeric arrays. The new input passes the whole value to each iteration. Existing connections keep their IDs. Duplicate sources, downstream dependencies and shared bodies are rejected. Use Check to validate the entire graph.
