# 11DJ　欠落したサブグラフの修復 / Repair missing subgraphs (IDE-007)

「依存関係」で未解決の行の「修復」を選択し、メインが空の .onm 定義ライブラリを指定します。公開 ID と版の両方が一致する定義と、その依存先だけを調べます。ファイル名は判定に使いません。

候補を加えた文書のコピーで、端子数・接続の型・参照先を Rust が検証します。同じ ID・版で内容が異なる既存定義は上書きしません。追加する定義を確認して「定義を追加して修復」を押すと、一度に反映します。実行は別操作です。

この段階では候補の追加後に文書全体の検証が通る必要があります。独立した参照が複数欠けている場合は、1件ずつ修復できません。型情報は現在の呼び出しと接続から確認できる範囲です。失われた定義の内部動作までは照合できません。

In Dependencies choose Repair for an unresolved row. Select an .onm library with an empty main graph. Matching uses public ID and version. Only the required definition and its dependencies are considered.

Rust checks the merged copy for port count, connected types and valid references. Conflicting definitions are rejected. Review the additions and apply them as a single undoable edit. Execution is separate.

The whole merged document must validate, so this step cannot repair independent missing roots one at a time. The current callers and connections constrain port types. The missing implementation's behavior cannot be inferred.

## 検証 / Verification

`python3 editor/test_repair.py` and `python3 editor/test_dependencies.py` cover same-name mismatches, ID and version checks, input and output type incompatibility, transitive dependencies, undo, redo and explicit execution.
