# 11BM　枠内で配線を解除 / Disconnect an input

[early_exit](../examples/early_exit.onm) の For を展開して加算を右クリックする。キーボードの場合は加算にフォーカスして Shift＋F10。入力 2 ← one を選ぶと、初期値や停止条件を残したまま増分だけを外せる。入力の選択をやめるには「取消」を押す。

[枠内配線](phase11bl.md) で定数 1 の出力から加算の 2 番に接続し直すと、履歴は [3, 4, 5] に戻る。解除した線の手動経路も戻すには、解除直後に「取り消し」を使う。

親画面で単独使用の For・While に対応。接続元 ID を解決できない入力の修復や型付き整数の再接続には本体の編集画面を使う。

Expand the For in **early_exit**. Right-click the addition or focus it and press Shift+F10. Choose **Input 2 ← one** to remove only the increment wire. Cancel leaves all connections intact. Reconnect the constant 1 to input 2 to restore [3, 4, 5]. To restore the original manual route as well, undo the disconnection.

This action is available on top-level For and While loops with a single caller. Use the body editor for unresolved inputs or to reconnect typed integers.
