# 11DD　表示名と注釈の検索置換 / Find and replace labels and annotations (IDE-008)

プロジェクトツリーの「表示名・注釈の置換」で検索語、置換後の文字、言語を指定し「変更を確認」を押します。メインとサブグラフの表示名・注釈から、変更する行だけを選びます。最初は全行が未選択です。1行は1項目の1言語分で、その中で一致するすべての箇所を置換します。適用した変更を一度に元に戻せます。

- 「項目全体」は両端が文字列の端か Unicode 空白の場合に一致します。`$STEP1 AB CF $STEP10` で `$STEP1` を `XX` に置換すると `XX AB CF $STEP10` になります。「部分一致」では語の途中も対象です。
- 日英の区切りは半角空白を含む ` / ` です。区切りがちょうど一つなら言語別、その他は共通です。区切りを曖昧にする置換や空の注釈は拒否します。
- ID、配線、演算、定数は対象外です。変更候補は 1 万件、変更後の候補文字列は合計 8 MiB までです。画面では 40 件ずつ表示します。

Open Replace labels and notes in the project tree. Enter the literal query and replacement, choose languages and preview. Select individual rows from the main graph or subgraphs. No row starts selected. Each row replaces all matches in one language of one field. Undo restores the batch.

Whole item requires Unicode whitespace or a string boundary at both ends. Replacing `$STEP1` with `XX` leaves `$STEP10` intact in this mode. Substring includes partial matches. Exactly one spaced slash separates Japanese and English. Other fields are shared. Ambiguous language splits and blank notes are rejected.

IDs, wiring, operations and constants are excluded. Preview shows 40 rows per page with up to 10,000 changes and 8 MiB of proposed text. The model handles multiple documents. This increment exposes the open project in the editor.

## 検証 / Verification

`python3 editor/test_replace_labels.py` checks language selection, Unicode boundaries, symbol literals, multi-document isolation, stale previews, IME guards and undo/redo.
