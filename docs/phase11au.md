# 11AU　反復履歴の表示 / Show iteration history

[wrap_loop](phase11ao.md) で「次の値」を For に変換する。メイン画面でそのループか出力端子を右クリックし、「反復履歴を表示」を選ぶ。初期値 2、増分 1、3 回なら、最終値 5 に加えて [3, 4, 5] を確認できる。0 回なら最終値は 2、履歴は空配列になる。

既存の履歴と表示器を優先して使い、足りないノードだけを追加する。追加は一度で取り消せる。通常の実行結果を表示できるメインの数値 For が対象。While とサブグラフ内部、数値以外の状態はこの操作の対象外。

In **wrap_loop**, wrap Next in a For loop. Right-click the loop or its output on the main diagram and choose **Show iteration history**. Starting at 2 and adding 1 three times gives [3, 4, 5] alongside the final value 5. Zero iterations return 2 and an empty history.

The command reuses an existing history and display. Undo removes any nodes added in that action. It is available only for numeric For loops on the main diagram.
