# 11GL　操作パネルから登録キーを選ぶ / Pick a registered case key

メインの文字列定数をケースや文字列分岐の先頭入力に直接接続すると、操作パネルに「キーを選択」が現れます。候補は接続先に登録されたキーを重複なく並べたものです。候補を絞り込み、選択して「適用して実行」を押します。文字列を手入力することもできます。

候補を選ぶと入力欄の下書きだけが変わります。適用すると、その端子からつながるすべての入力に同じ値が渡ります。候補にない入力の処理は各接続先の既定動作に従います。配線図上のプレビュー選択は実行に影響しません。

空文字列、空白、合成済み文字と結合文字、CR・LF・CRLF を区別します。改行が入力欄で同じに見えても選択したキーの原文を適用します。自由に書き換えた場合は入力欄の文字列を使います。

A Main string constant wired directly to a case selector or text branch gets a Choose key button. Search the combined list of distinct keys, choose a draft value and select Apply & run. Manual typing remains available.

Applying a key sends the same value to all consumers of that terminal. Each receiver handles unmatched keys independently. The diagram preview does not change execution. Selecting a key preserves the exact text, including empty strings, whitespace, composed and decomposed Unicode, CR, LF and CRLF. Editing the field uses its new text.
