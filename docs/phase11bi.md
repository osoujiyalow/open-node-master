# 11BI　列挙ケースの展開 / Inspect enum cases

[enumeration](../examples/enumeration.onm) の「項目別の値」で ＋ を押す。停止は #0 で値 0、計測中は #2 で値 42。英語に切り替えると #2 の名称は Measuring になる。項目名の変更や並べ替えをしても分岐は項目 ID に対応する。

表示だけを「停止」にしても、入力の「動作モード」が「計測中」なら実行結果は 42。分岐を編集するにはノードの見出しを押して設定欄を開く。

In **enumeration**, expand **Value by mode**. Stop (#0) maps to 0 and Measuring (#2) maps to 42. Switching languages, renaming or reordering items preserves their IDs. Previewing Stop leaves the Mode input on Measuring, so the result remains 42. Select the node header to edit its settings.
