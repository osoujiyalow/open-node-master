# 11EK　プレビューから選択行を編集 / Edit the previewed case

文字列ケースの枠を展開して、選択欄や[検索](phase11ej.md)で項目を表示します。「ケースを編集」を押すと、そのキーの入力欄が見える位置まで移動し、先頭にカーソルを置きます。文字は選択しません。既定の場合は既定値の欄に移ります。

編集欄の表示では同じに見える CRLF と LF は、元の項目番号で区別します。空のキー、文字列 default、既定値も区別します。開いただけでは変更は確定しません。日本語の変換が終わってから「適用」を押します。

Expand a text case and select an entry or use [Find](phase11ej.md). Edit cases scrolls to the matching key with the caret at the start and no text selected. Previewing the fallback focuses the default value.

The original position distinguishes CRLF and LF even when textareas render them identically. The empty key, literal default and fallback remain separate. Opening the editor does not apply changes. Finish IME composition before choosing Apply.
