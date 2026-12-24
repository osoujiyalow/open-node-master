# 11BL　展開したループ内で直接配線 / Connect nodes inside an expanded loop

例題 [early_exit](../examples/early_exit.onm) の For 本体を開き、加算の 2 番目の入力を右クリックして配線を解除する。親画面に戻り、For の ＋ を押す。

1. 定数 1 の右側にある小さな丸を押す。空き入力に番号が現れる。
2. 加算の 2 番を押す。確認だけなら、同じ出力をもう一度押すか Esc で取り消せる。
3. 実行して履歴 [3, 4, 5] を確認する。内部の接続は 1 回で取り消せる。

メイン画面の For・While で本体が共有されていない場合に使用できる。引数・対応する定数・[対象演算](phase11bj.md)・[追加演算](phase11bk.md) から、対応演算の空き端子へ接続する。子ノードの中央を押すと従来の編集画面が開く。親の出力を先に選ぶと固定入力の追加になる。

In **early_exit**, open the For body and disconnect the second operand of the addition. Return to the parent and expand the loop. Click the small output circle on the constant 1, then input 2 on the addition. Run to recover the history [3, 4, 5]. Press Escape or select the same output twice to cancel a pending connection.

The shortcut works on unshared, top-level For and While bodies. Use parameters, supported constants or supported operations as sources. Only open operands accept connections. The parent graph stays unchanged. Click the center of a child to open the body editor.

この操作で渡せる型は通常の数値、真偽値、文字列、通常の数値配列。型付き整数などは本体の編集画面で配線する。

Supported types are ordinary numbers, Booleans, text and ordinary numeric arrays. Use the body editor for typed integers and other types.
