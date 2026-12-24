# 11FH　Forの枠に配線して反復結果を収集 / Collect loop values by wiring to the For border

1. early_exit の例で For を「＋」から展開します。内側の加算ノード next の出力端子から、右下の「収集」へドラッグします。端子を順番にクリックしても開けます。
2. ダイアログの「収集する値」に next が入ります。全反復を選んで確定すると、収集ノードと表示器が追加されます。
3. 実行すると停止条件が成立した回を含め `[3,4,5]` になります。採用条件を done にすれば `[5]` です。取消では文書は変わらず、確定後は1回の元に戻す操作で追加を取り消せます。

この配線操作はメイン上で本体を共有していない For の、引数以外の有効な数値出力を対象にしています。既存の「収集」ボタンからも値と条件を選べます。While には追加していません。

Expand the For loop in early_exit. Drag the next output to Collect at the lower right or click the two terminals in sequence. Confirm collection for all iterations to add a collector and display. The result includes the stopping iteration, giving `[3,4,5]`. With done as the acceptance condition it gives `[5]`. Cancel leaves the document intact. One undo removes the change.

This shortcut accepts valid numeric outputs other than parameters inside a main-graph For with an unshared body. The existing Collect button remains available for choosing values and conditions. While loops are outside this shortcut's scope.
