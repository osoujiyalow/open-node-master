# 11DK　複数の欠落参照を一括修復 / Repair multiple missing references (IDE-007)

「依存関係」で未解決行の「修復」を開き、欠落した定義をすべて含むように .onm ライブラリを複数選択します。各ファイルは単体で検証可能な、メインが空の定義ライブラリを指定します。各 8 MiB、計 16 MiB、最大 16 件です。同じ名前のファイルは同時に指定できません。

メインとすべてのサブグラフから不足する ID・版を求め、その依存先も確認します。不要な定義は取り込みません。同一の共通定義は再利用し、既存の配置を優先します。既存の配置がない重複定義には最初の候補の配置を使います。必要な定義に競合・不足や端子の型の不整合があれば変更しません。

検証後に追加する一覧を確認し、まとめて適用します。一度の取り消しで修復前に戻ります。候補の読み込みと検証でグラフを実行することはありません。

Choose Repair for an unresolved dependency and select enough libraries to supply all missing definitions. Each .onm must be a valid standalone library with an empty main graph and a distinct file name. Select up to 16 files, 8 MiB each and 16 MiB total.

The editor checks every reference in the main graph and definitions. Only missing definitions and their dependencies are considered. Identical shared definitions are reused. Local layout takes priority, then the first selected copy. Conflicting definitions, unresolved targets or incompatible ports prevent application.

Review the additions before applying. One undo restores the previous state. Reading and validating candidates never runs the graph.

## 検証 / Verification

`python3 editor/test_multi_repair.py` and `python3 editor/test_repair.py` check independent missing references, order, conflicts, type checks, history and explicit execution.
