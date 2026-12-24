# 11BU　文字列定数 / Text constants in expanded loops

例 `early_exit` の For を展開します。「＋ 枠内に追加」から「文字列定数」を選ぶと、空文字が入ります。鉛筆で「あ」を入力し、「適用」を押します。文字数（length）につなぐと 1、UTF-8 バイト数（byte_length）なら 3 です。数値出力は「次回値」に接続できます。

Expand the For in **early_exit**. Choose **+ Add inside → Text constant**. Click the pencil, enter あ and apply. Connect it to length for a scalar count of 1 or byte_length for a UTF-8 size of 3. Wire the numeric result to Next.

通常の欄では Enter で改行し、前後の空白と結合文字をそのまま残します。空欄も有効です。変換中は確定を保留します。既存の値に CR がある場合だけ、改行の種類を保つため引用符を含む JSON 文字列で編集します。例えば `"測定\r\n"` を `"測定開始\r\n"` に変えると末尾の CRLF が残ります。

In the ordinary field Enter inserts a newline. Empty text, surrounding spaces and combining characters are preserved. Apply is blocked during composition. If the existing value contains a carriage return, the editor uses a quoted JSON string so edits preserve the exact line endings. For example, change `"Read\r\n"` to `"Start\r\n"`.

共有していないメイン画面の For・While が対象です。保存形式に変更はありません。
Available in unshared top-level For and While loops. The file format is unchanged.
