# 11FN　操作パネルで制御器と表示器を追加 / Add controls and indicators on the front panel

メインの操作パネルで空白を右クリックします。パネルにフォーカスして Shift+F10 を押しても開けます。矢印キーで選び、Enter で追加、Esc で取り消します。数値、真偽値、文字列、数値配列、列挙、真偽値配列、乱数状態の制御器と、接続後に値の型が決まる表示器を選べます。

パネルでは対象の一覧の末尾に追加し、タブ表示なら対応するページへ切り替えます。パネル上の任意位置への配置には未対応です。配線図では入力は左、出力は右から空き位置を探します。表示器には配線が必要です。編集中の値は未適用のまま保ち、端子追加だけを一度で取り消せます。サブグラフを開いている間や実行中は追加できません。

Right-click blank space on the main front panel or focus the panel and press Shift+F10. Choose with the arrow keys, add with Enter or cancel with Esc. The palette offers numeric, Boolean, text, numeric array, enum, Boolean array and RNG state controls plus a display whose type follows its wire.

Items append to their section and reveal the corresponding tab. Free positioning on the panel is pending. Diagram terminals seek free space from the left for inputs and the right for outputs. Wire the new display before running. Insertion is one undoable edit and leaves pending values unapplied. The palette is unavailable inside a subgraph or during execution.
