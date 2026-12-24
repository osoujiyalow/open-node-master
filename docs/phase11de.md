# 11DE　複数文書の検索と置換コピー / Multi-file search and replacement copies (IDE-008)

[表示名・注釈の置換](phase11dd.md)で、編集中のプロジェクトに追加して複数のファイルを選べます。検索条件を指定して「変更を確認」を押し、文書名、グラフ、項目 ID、言語、置換前後を確認します。選択した行だけを適用します。

- 編集中の文書はまとめて元に戻せます。追加文書だけを変更する場合は編集中の内容と履歴に触れません。
- 追加文書は閉じる前に各コピーのボタンで保存します。例えば first.onm のコピー名は first-edited.onm です。ファイル名の重複や編集中の保存名との衝突を拒否します。元のファイルには書き込みません。
- 追加は最大 16 件、各 8 MiB、合計 16 MiB です。Rust で読み込み、コピーも再検証します。グラフは実行しません。旧形式は通常の読み込みと同様に形式 2 で出力します。安全に往復できない JSON 整数は拒否し、型付き整数の十進文字列は保持します。

Select additional files in [Replace labels and notes](phase11dd.md). Preview by document, graph, ID and language. Only selected changes apply.

- The open project's changes form one undo step. Selecting only external rows leaves the current project and history intact.
- Download each edited copy before closing. For example, first.onm yields first-edited.onm. Duplicate names and collisions with the active save name are rejected. Originals remain untouched.
- Select up to 16 additional files, 8 MiB each and 16 MiB total. Rust decodes inputs and rechecks copies without running any graph. Older files are written as v2. Unsafe JSON integers are rejected while typed decimal strings retain their precision.

## 検証 / Verification

`python3 editor/test_replace_files.py` checks both languages, duplicate JSON keys, file name conflicts, mixed edits, downloaded content, Rust readback and undo/redo.
