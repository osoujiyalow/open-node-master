# 11EG　ループ枠で未使用の固定入力を削除 / Remove an unused input on a loop frame

For または While を展開します。左下の「末尾を削除」にカーソルを重ねると対象の端子IDを確認できます。押すと最後の固定入力とその配線・経路・端子位置をまとめて削除します。親の接続元ノードは残ります。取り消し1回で復元できます。

本体を共有している場合や、末尾の固定入力が本体内の配線、順序指定、出力、停止条件、条件収集、監視などで使われている場合は表示しません。未接続の親入力が残っている場合も対象外です。末尾が使用中でも、さかのぼって別の入力を削除することはありません。

Expand a For or While frame. Hover over Remove last in the lower left to check the terminal ID. A click removes the trailing fixed argument, parent wire, manual route and terminal position together. The source node stays in place. Undo restores the edit in one step.

Shared bodies, unwired parent inputs and referenced trailing parameters are protected. Uses include data and ordering edges, outputs, stop conditions, conditional collection and debug references. The action never skips a used input to delete an earlier one.
