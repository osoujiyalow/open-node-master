# 11CI　旧版と比較 / Compare projects

## 日本語

プロジェクト欄の「旧版と比較」を選び、以前保存した .onm を指定します。画面を開いた時点のプロジェクトと比較するので、保存前の変更も含まれます。現在の文書を上書きしたり、グラフを実行したりすることはありません。

「処理」ではノードの変更項目とサブグラフ端子の変更を分けます。「配置」では旧値から新値への変化を示します。50行ごとに表示し、長い名前や配置値は一部を省略します。完全な配置値は [CLI](phase11ch.md) で確認できます。各文書は 8 MiB 以内です。読み込みに失敗したら同じ画面で別のファイルを選べます。

## English

Choose Compare in the project tree and select an earlier .onm file. The editor compares that file against the snapshot taken at dialog open, including unsaved edits. Neither graph runs. The open document and undo history are preserved.

Graph rows identify changed fields and show port changes separately. Layout rows preview old and new values. Each page contains up to 50 entries. Long identifiers and previews are abbreviated. Use the [CLI](phase11ch.md) for full layout values. Each document is limited to 8 MiB. Retry a failed comparison by choosing another file.

`python3 editor/test_compare.py`
