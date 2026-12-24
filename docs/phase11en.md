# 11EN　列挙の下書きと表示言語 / Enum draft language changes

列挙選択のプロパティで日本語と英語を切り替えると、未適用の追加・削除・並べ替え、選択ID、入力途中の新規ID、原名と翻訳が残ります。表示名は切替先の言語になります。列挙分岐では項目IDごとに入力中の値を保持し、既定値や不完全なJSONも引き継ぎます。

両方の画面で型ID、ラベル、先行ノードの下書きも保持します。切り替えは適用操作を兼ねません。別のノードを開く前に「適用」を押してください。

Switching languages in the enum selector inspector keeps pending additions, deletions, ordering, selection ID, new ID text, original names and translations. The selected caption follows the new language. Enum case output drafts remain bound by item ID, including incomplete JSON and the fallback field.

Both forms keep type ID, label and predecessor text. Switching languages does not apply edits. Apply before leaving the node.
