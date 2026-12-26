# 11FX　配線図と操作パネルを並べて表示 / View the diagram and front panel side by side

上部の「並べて表示」を押すと配線図と操作パネルを同じ文書のまま開けます。配線図の空白を右クリックして定数を置くと、メインの定数は操作パネルにも現れます。パネルで入力を変更し、「適用して実行」を押すと両方の表示に結果が反映されます。配線図でサブグラフを開いていても、操作パネルはメインを表示します。

入力が未適用の間は図を一時的にロックし、引きかけの配線を取り消します。適用または入力を戻すと編集を再開できます。入力エラーがあるとその欄に戻ります。入力の適用後も Delete キーで図のノードを消さないようフォーカスをパネルに保ちます。

並列表示では左右のサイドバーを隠します。プロパティの詳細は「配線図」で確認します。デバッグ開始時は配線図の単独表示に戻ります。幅700px未満の並列表示は上下の配置です。経験者による見た目と操作性の受入評価は未実施です。

Choose Side by side to work with the same document in the diagram and front panel. Add a constant to Main from the canvas palette and edit its control on the panel. Apply & run updates both views. The panel always shows Main, even when the diagram shows a subgraph.

Pending inputs lock the diagram and cancel any unfinished wire. Apply or reset to resume editing. Invalid fields keep focus. After applying inputs, focus stays in the panel to prevent Delete from removing a selected node.

The paired layout hides the sidebars. Choose Diagram for the inspector. Debugging uses the diagram alone. Below 700 px the paired views stack vertically. The user evaluation in [scenario 12](requirements/scenarios.md) remains pending.
