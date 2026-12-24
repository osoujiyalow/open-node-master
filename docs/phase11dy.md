# 11DY　端子 ID で呼び出し先を切り替える / Reconnect by port ID

呼び出しノードを選び、変更先の版を選んで「入力端子IDでつなぎ替え…」を開きます。旧番号、新番号、端子 ID、配線元を確認し、「つなぎ替える」を押します。通常の「適用」は従来どおり端子番号を維持します。

Select a call, choose the target version and open **Reconnect by input ID…**. Review the old and new positions, stable IDs and sources before reconnecting. Ordinary Apply keeps positional wiring.

- 温度差の計算で試料と基準の入力位置が逆になっても、ID が同じなら配線元と手動で設定した折れ点を一緒に移します。一度の取り消しで元に戻せます。
- 入力 ID の集合と型が一致し、未配線の任意入力が変更後も末尾に並ぶ場合に利用できます。省略した入力には変更先の既定値を表示します。変更後の文書を実行せず検証します。
- ラベルや先行ノードの未適用の編集がある場合は、元の呼び出し先で先に適用します。

For a temperature difference, switching the positions of sample and reference preserves their sources and manual wire bends. Undo restores the previous call in one step. The input IDs and types must match. Omitted arguments must remain trailing and use the target defaults shown in the preview. The editor validates the resulting document without running it. Apply any pending label or dependency changes to the original target first.

[日英のブラウザー試験 / Browser test](../editor/test_port_rewire.py)
