# 11BN　枠内に追加 / Add inside a loop

[early_exit](../examples/early_exit.onm) の For を展開する。親の配線を表示したまま、増分を 1 から 2 へつなぎ替える手順。

1. 枠の「＋ 枠内に追加」から定数を追加し、鉛筆で 0 を 2 に変更する。
2. 枠内の加算を右クリックし、入力 2 ← one を解除する。
3. 新しい定数の丸を押して加算の 2 番に接続する。実行すると履歴 [4, 6]、完了回数 2、最終値 6 になる。

対象はメイン画面で本体を共有していない For・While。数値定数と [19 演算](phase11bk.md) を選べる。演算を追加したら空き入力をつないでから実行する。従来どおりパレットから図へドロップすると本体の編集画面が開く。

Expand the For in **early_exit**. Choose **+ Add inside** and insert a constant. Use the pencil to change 0 to 2. Right-click the addition and disconnect input 2. Wire the new constant to input 2. Run to see [4, 6], two completed iterations and a final value of 6.

The shortcut supports numeric constants and 19 operations on unshared top-level For and While loops. Connect any empty inputs before running. Dropping from the palette still opens the body editor.
