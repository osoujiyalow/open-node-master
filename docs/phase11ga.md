# 11GA　Forで囲むときに反復回数を直接指定 / Enter an iteration count when wrapping a For loop

加算器などの処理を選び、右クリックして For で囲む操作を開きます。初期値の入力を選び、「回数を指定して数値ノードを追加」にチェックして、反復回数を入力します。半角・全角の数字で 0 から 100000 までの整数を受け付けます。既存ノードから回数を受け取る方法も使えます。

例として、2 と 1 を加算し、2 の入力を初期値にして 3 回繰り返すと、最後の値は 5 です。「反復履歴を表示」で出力を追加して再実行すると、各回の値は [3, 4, 5] になります。0 回なら初期値をそのまま返します。

回数用の定数を親の配線図に追加し、For の回数入力につなぎます。囲み操作と定数の追加は一度で取り消せます。既存の ID、未解決の接続元、保存した配置や配線経路の ID を避けて採番します。

Right-click a selection and wrap it in a For loop. Choose the initial input, check Enter a count and add a numeric node, and enter an integer from 0 through 100,000 in ASCII or full-width digits. An existing source may still supply the count.

For 2 + 1 with 2 as the initial value, three iterations return 5. Add an iteration history display and run again for [3, 4, 5]. Zero iterations return the initial value. Wrapping and adding the wired count constant on the parent diagram are one undoable change. IDs referenced by unresolved inputs, saved positions and routes remain reserved.
