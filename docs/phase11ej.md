# 11EJ　ケースの全ページ検索 / Find cases across all pages

ケースを展開し「検索」を押します。文字列キーの一部、列挙項目の表示名またはIDで探せます。実行中は終了を待って検索します。100件ずつ表示し、候補を選ぶと元のケースをプレビューします。検索・選択だけで文書や実行結果を変更しません。

- 日本語の変換中は絞り込みと選択を保留します。確定後に検索し、Escで閉じます。
- 検索では英字の大文字と小文字を区別しません。合成済み文字と結合文字を区別します。実行時のキー照合は従来どおりです。
- 空の検索欄ですべての登録項目を表示します。空文字列のキーや文字列 default も含まれます。どのキーにも一致しないときの既定値は枠の選択欄で確認できます。

After execution finishes, expand a case and select Find to search substrings of keys, enum captions or IDs across all pages. Choose a result to preview the original entry. Pages show up to 100 matches. Searching does not edit the document or execute it.

The query waits for IME commit. Search ignores English letter case and preserves distinct Unicode sequences. Runtime matching remains exact. An empty query lists all explicit entries, including the empty string and literal default. Use the frame selector to inspect the fallback.
