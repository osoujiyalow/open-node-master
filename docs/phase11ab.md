# 11AB　文字列の編集 / Text editing

[例題 text_edit](../examples/text_edit.onm) では、先頭に全角空白、末尾に半角空白を含む「　Straße 測定 測定 」を使う。

1. 両端の空白を除くと「Straße 測定 測定」になる。先頭だけを指定すると末尾の空白は残る。
2. 「測定」を「ABC測」に置換すると「Straße ABC測 ABC測」になる。置換ノードに追加出力端子を接続し、count を選ぶと件数 2 が得られる。
3. 大文字にすると「STRASSE ABC測 ABC測」、小文字にすると「straße abc測 abc測」になる。ß は大文字化で 2 文字に展開する。

検索語を空にすると EMPTY_NEEDLE。置換語を空にすると一致箇所を削除する。文字列の上限 16 MiB を超える結果は途中で切らず、LIMIT を返す。

## English

Run `onm-cli run examples/text_edit.onm`. Trim removes Unicode whitespace from the selected ends and keeps internal spaces. Replace reads the original text from left to right and counts non-overlapping matches on its count port. Replacing aa in aaa with X returns Xa and a count of one. Inserted text is never searched again.

Case conversion uses Unicode rules independent of the editor language. It can expand characters such as ß into SS. An empty search term and an output larger than 16 MiB are errors. An empty replacement deletes matches.
