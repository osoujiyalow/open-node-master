# 11GJ　ループの展開位置に戻る / Return to an expanded loop

展開した For・While の「i 反復番号」、内部ノード、停止条件から定義を開き、配線図の上の左矢印で戻ります。元のループを展開したまま選択し、配線図の倍率・表示位置と、ループ内の縦横のスクロール位置を復元します。内部に変更があれば現在の内容で枠の大きさを計算します。

戻り先は親のグラフとループの ID、定義の版で区別します。表示位置は保存文書に追加しません。画面の大きさが変わって枠全体が見えなくなる場合は枠を見える位置に戻します。折り畳んだループから開いた場合の動作は従来どおりです。

Open a definition from the iteration shortcut, a body node or a stop control. The arrow above the diagram returns to the selected, expanded For or While with the original diagram zoom and pan and the internal horizontal and vertical scroll positions. Frame size follows the current contents.

Return navigation checks the parent, loop ID and definition version. Viewport state stays out of saved files. Resizing can bring an entirely offscreen frame back into view. Entry from a collapsed loop retains its previous behavior.
