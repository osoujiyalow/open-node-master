# 11EL　文字列ケースのページ編集 / Paged text case editing

開く時点で201件以上ある場合、インスペクターとケース編集画面の両方で、入力欄を100件ずつ表示します。展開した枠の[検索](phase11ej.md)から選択して「ケースを編集」を押すと、該当ページのキーに移動します。ケースを追加すると末尾のページに移ります。

ページを移っても未完成のJSONや入力中のキーは下書きとして残ります。変換中はページを移りません。「適用」で非表示のページも検査し、重複キーや不正なJSONは修正する行を表示します。適用するまでプロジェクトは変わりません。下書きはページ間の移動に限って保持し、画面を閉じると破棄します。

Both editors show 100 entries per page when opened with more than 200 text cases. Edit cases goes to the previewed key. Adding an entry goes to the last page.

Paging keeps raw drafts, including incomplete JSON. IME composition blocks page changes. Apply validates all pages, revealing duplicate keys or invalid JSON. The project remains unchanged until Apply. Closing the editor discards drafts.
