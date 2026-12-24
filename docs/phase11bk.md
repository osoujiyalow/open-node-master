# 11BK　枠内の配列・文字列への配線 / Connect arrays and text to loop operands

[枠内へ直接配線する方法](phase11bj.md) で、反復中に使う数値配列や文字列を親画面から渡せる。配列は毎回全体を渡す。例えば要素取得の 1 番に配列、2 番に反復番号をつなぐと、各回で別の要素を読める。

| 演算 / Operation | 1 | 2 |
|---|---|---|
| 要素取得・末尾追加 / Index, append | 数値配列 / Number array | 数値 / Number |
| 要素数・合計 / Size, sum | 数値配列 / Number array | — |
| 文字数・UTF-8 バイト数 / Length, byte length | 文字列 / Text | — |
| 符号反転・絶対値・逆数 / Negate, absolute, reciprocal | 数値 / Number | — |
| 論理否定 / NOT | 真偽値 / Boolean | — |
| 排他的論理和 / XOR | 真偽値 / Boolean | 真偽値 / Boolean |

Wire an output from the parent to a numbered free input in an expanded loop. A fixed array input passes the entire array on each iteration. To read consecutive elements, wire the array to input 1 of Index and the iteration counter inside the body to input 2. A type mismatch leaves the graph unchanged.

この操作の配列入力は通常の数値配列が対象。整数や f32 の型付きベクトルは対象外。

These array inputs accept ordinary numeric arrays. Integer and f32 vectors are outside the scope of this shortcut.
