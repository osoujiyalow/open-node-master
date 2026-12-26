# 11FY　並べて表示したまま端子と部品を往復 / Locate terminals and controls without leaving the paired view

「並べて表示」の操作パネルで「↗ 端子」を押すと、パネルを開いたままメイン配線図の対応ノードを中央に表示します。メインの対象ノードを右クリックして「操作パネルで表示」を選ぶと、対応する入力欄または表示器に移動します。タブが違う場合は自動で切り替えます。

パネルから図へ移動するときは入力をまとめて検証し、変更を一度で適用します。誤りがあれば入力欄にとどまります。表示名やサブグラフのノード ID が同じでも、メインの端子とだけ対応付けます。単独表示同士の切替も引き続き使えます。

In Side by side, choose ↗ Terminal to center a control or indicator's node on the main diagram without closing the panel. Right-click a matching node on Main and choose Show on front panel to focus its control or indicator. Tabs switch automatically.

Moving from panel to diagram validates pending inputs together and commits them as a single edit. Invalid fields keep focus. Only Main participates, even when another graph has identical IDs or captions. Standalone views keep their previous navigation.
