# 11CN　サブグラフのループ内で直接配線 / Wiring in nested loops

## 日本語

呼び出し先のサブグラフで For または While を展開します。「枠内に追加」から定数や演算を追加し、出力の丸を選んで入力番号へ接続します。右クリックで接続を解除したり、未使用のノードを削除したりできます。次回値と停止条件の端子も枠内から接続できます。

[定数編集](phase11cm.md)と同じく、本体からメインまでの呼び出し元が各段で一つの場合に使えます。途中に共有定義がある場合は、固定入力の追加やパレットからのドロップでも本体を変更しません。共有先を意図的に変更するときは定義を開きます。

## English

Expand a For or While inside a subgraph. Add a constant or operation, then connect its output to a numbered input, Next or Stop. Right-click to detach inputs or remove an unused node. Changes are undoable in the containing diagram.

As for [literal editing](phase11cm.md), each definition on the path to main requires a unique caller. Shared paths also block fixed input additions and palette drops. Open a definition explicitly to edit shared content.

`python3 editor/test_nested_wire.py`
