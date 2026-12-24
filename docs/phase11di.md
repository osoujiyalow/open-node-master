# 11DI　対象環境と実行計画の表示 / Target plan viewer (IDE-003)

プロジェクトツリーから「実行計画」を開きます。画面を開いた時点の文書を使い、対象を切り替えるたびに [Rust の計画生成処理](phase11dh.md) で確認します。実行先の設定や保存内容は変わりません。

`synchronized` を開くと、「計算のみ」では収録に対応しないため source0 と source1 を表示します。「模擬収録あり」に切り替えると全6ノードを3段階に分けて表示します。グラフ名、レベル、ノード ID を 100 件ずつ確認できます。別の文書を読み込むと表示を閉じます。

Choose Plan in the project tree. Each target change rechecks the document captured at dialog open with the [Rust planner](phase11dh.md). The preview leaves run settings and project data unchanged.

For `synchronized`, Compute only reports two unsupported acquisition nodes. Mock acquisition shows six nodes in three dependency levels. Pages show up to 100 entries with graph identity, level and node ID. Opening another document closes the preview.

## 検証 / Verification

`python3 editor/test_target_view.py` checks target changes, a deliberately delayed worker response, document replacement, narrow-screen controls, incomplete wiring and no run or acquisition side effects.
