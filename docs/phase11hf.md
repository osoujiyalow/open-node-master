# 11HF　ループ内で不明な接続元を解除 / Disconnect an unresolved loop input

[短い赤い破線](phase11he.md)が付いた For・While 内の演算ノードを右クリックします。キーボードではノードにフォーカスして Shift+F10 を押します。「接続元が見つかりません」と表示された入力の番号と ID を確認し、その入力を選びます。デバッグ表示中は、実行を停止して「入力配線を解除…」から同じ一覧を開けます。

例えば、入力1が削除済みの「測定値」、入力2が「前回値」につながっている場合、入力1を解除しても入力2はそのままです。選んだ入力の経路も削除されます。1回の取消で元の参照と経路が戻ります。

操作できるのは単独で使っているループ本体の対応ノードです。選択中に接続元が復活したり、入力が別の接続に変わったりしたときは、その時点の配線を残します。再度、対象を確認してください。

## English

Right-click a supported node inside an expanded, unshared For or While loop, or press Shift+F10. In debug view, stop execution and select **Disconnect input…**. Choose the slot marked **Missing source**. Other operands keep their positions. Undo restores the reference and route. The dialog rejects changes if the source reappeared or the connection was replaced.

[回帰試験 / Regression test](../editor/test_inner_repair.py)
