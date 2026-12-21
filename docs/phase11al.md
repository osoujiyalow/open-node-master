# 11AL　パスの判定 / Path classification

[例題 path](../examples/path.onm) を実行すると、POSIX の `../data` は相対、`/data` は絶対になる。Windows ではドライブとルートを持つ `C:\計測\..\data` は絶対になる。パスノードを選び、書式を切り替えて同じ文字列を比較できる。

入力の文字列と書式、絶対パスかどうかを保持する。`..` はそのまま残す。空文字と NUL を含む文字列は PATH_INVALID エラーになる。ファイルを開く処理や存在確認は行わない。

## English

Run `onm-cli run examples/path.onm`. The selected style controls interpretation on every host. A Windows drive-relative path such as `C:data` and a rooted path without a drive such as `\data` are not fully absolute. A UNC path with server and share is absolute.

The output retains the original UTF-8 text, including parent components. Empty strings and embedded NULs are rejected. The node neither resolves paths nor accesses the filesystem. Pass text into a subgraph and classify it inside the graph.
