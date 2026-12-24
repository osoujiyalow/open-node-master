# 11CB　分岐先を検索 / Find a branch target

文字列キーが21件以上ある分岐を選択すると、プロパティに検索欄が表示されます。キーまたはサブグラフ ID の一部を入力します。空白・大文字小文字・結合文字をそのまま比較し、日本語を変換している間は絞り込みません。

Select a text branch with more than 20 keys. In Properties, enter part of a key or target subgraph ID. Matching preserves spaces, case and combining characters. The search waits for IME composition to finish.

1ページに20件と既定の分岐先を表示します。件数は既定行を含みません。該当なしでも既定行は選択できます。検索結果を選んで「分岐先を開く」を押します。表示時の ID と版が一致し、参照先が一意の場合だけ開きます。検索と移動は履歴に残りません。

Each page lists up to 20 matches plus the default. The count excludes the default, which remains available with zero matches. Select a result and choose **Open target**. The displayed ID and version must still resolve uniquely. Searching and navigating do not add undo entries.

[日英の試験 / Bilingual test](../editor/test_branch_picker.py) · 20, 21, 1,020 keys
