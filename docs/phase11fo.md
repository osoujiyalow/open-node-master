# 11FO　操作パネルと配線図の端子を相互に移動 / Navigate between front panel items and diagram terminals

操作パネルの制御器や表示器にある「↗ 端子」を押すと、メイン配線図の対応ノードを選択し、中央に表示します。通常の画面切替と同じく、未適用の入力は検証してまとめて適用します。入力に誤りがあるとパネルにとどまり、該当欄を示します。

逆に、メイン配線図の対象ノードを単独で右クリックし、「操作パネルで表示」を選びます。タブ表示では該当ページが開きます。表示名が同じ場合もメインのノード ID で区別し、重複 ID やサブグラフ内の同名端子を誤って選択しません。実行中は利用できません。

Choose ↗ Terminal on a control or indicator to select and center its node on the main diagram. As with normal panel exit, pending inputs are validated and applied together. An invalid draft keeps the panel open and reveals the field.

Right-click a single matching node on Main and choose Show on front panel to focus its control or indicator, switching tabs as needed. Navigation checks identity and uniqueness on Main, independent of captions or IDs in a subgraph. It is unavailable during execution.
