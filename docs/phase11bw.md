# 11BW　枠内のドラッグ配線 / Drag wiring inside loops

例 `early_exit` を選び、For を展開します。反復番号 i の右の丸を押したまま、右端の「次回値」へ動かし、端子が強調表示されたら離します。実行すると履歴が [0, 1, 2, 3, 4] になります。取り消すと元の加算結果に戻ります。

Expand the For loop in **early_exit**. Drag the output circle of iteration index i onto **Next**. Release over the highlighted terminal and run. History becomes [0, 1, 2, 3, 4]. Undo restores the addition.

- 空き入力、次回値、停止条件が対象です。停止条件は While と早期終了を有効にした For に表示されます。入力型や循環、共有本体の制限はクリック配線と同じです。
- Use empty inputs, Next, or Stop. Stop is available for While and early-exit For loops. Type, cycle and sharing checks are the same as for click wiring.
- Esc、端子の外で離す、スクロール、画面のフォーカス喪失、IME の変換開始で取り消します。クリックで端子を順に選ぶ方法も使えます。
- Press Escape, release outside a socket, scroll, let the window lose focus or start IME composition to cancel. Selecting the two sockets by clicking still works.
