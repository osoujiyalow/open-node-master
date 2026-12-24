# 11CG　サブグラフの依存関係 / Subgraph dependencies

## 日本語

プロジェクト欄の「依存関係」で現在の配線図を起点に呼び出し先を確認できます。名前を選ぶとその版の定義に移動します。参照元の番号は一覧の行番号です。同じ定義に複数の経路がある場合は最短の深さで表示します。間接の数字は起点からの呼び出し回数です。

通常呼び出し、For・While の本体、順次領域と後始末、条件分岐の各候補を対象とします。循環は同じ ID と版を再展開せず、戻りの参照元を残します。未解決の行は移動できません。50行ごとに表示します。表示や移動だけでは実行、保存、編集履歴への追加はありません。

## English

Choose Dependencies in the project tree. The active diagram is the root. Open a resolved definition by selecting its versioned name. Parent numbers refer to list rows. Each ID and version appears once at its shortest distance, including direct calls, loop bodies, sequence steps and cleanup, and all potential branch targets.

Back edges remain visible without expanding cycles again. Missing targets are listed without navigation. Pages contain up to 50 rows. Viewing and navigating do not execute, save or change undo history.

`python3 editor/test_dependencies.py`
