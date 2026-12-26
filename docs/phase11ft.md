# 11FT　見つからない接続元を入力端子に表示 / Mark missing sources at the affected inputs

入力に記録された ID が現在のグラフ内にない場合、入力に赤い × と短い破線が付きます。端子にポインターを合わせると、見つからない ID を読めます。正しい出力を選んで該当する入力をクリックするか、入力の右クリックから配線を解除します。Undo で参照が元に戻ると印も戻ります。

メインとサブグラフを別々に扱い、別のグラフに同じ ID があっても自動接続しません。空欄の入力にはこの印を付けません。この表示は型の不一致や重複 ID の診断を含みません。

A red cross and a short dashed line identify an input whose saved source ID is absent from this graph. Hover to read the ID, then connect the correct output or right-click to disconnect. Undo restores both the reference and the warning.

Main and subgraphs have independent IDs. An ID in another graph cannot resolve a reference. Empty slots, type errors and duplicate IDs are outside this check.
