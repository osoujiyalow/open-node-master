# 11DC　サブグラフの一括開閉 / Collapsible subgraph tree (UI-012)

プロジェクトツリーの「サブグラフ」を閉じると、メインを残して全定義を折りたためます。開き直すと個々のノード一覧の開閉状態が戻ります。`conditional_regions` の start を展開し、グループを閉じてから start を検索すると、一致した枝が一時的に展開されます。検索を消すと元に戻ります。

変換候補の編集中は検索結果を維持し、確定または取消後に検索欄と同期します。表示状態を変えても編集履歴やファイルの内容は変わりません。

Collapse Subgraphs to hide all definitions while leaving Main visible. Reopening restores each definition's expansion state. In `conditional_regions`, expand start, collapse the group and search for start. Matching branches open temporarily. Clearing the filter restores the previous view.

Filtering waits for IME completion or cancellation. Navigation preferences do not edit the document or its undo history.

## 検証 / Verification

`python3 editor/test_tree_rows.py` and `python3 editor/test_projects.py`

非再帰の走査で 5 万階層を検証し、非表示の枝でも重複 ID、親の欠落、循環を拒否します。The iterative traversal is tested to 50,000 levels. Duplicate IDs, missing parents and cycles are rejected even when hidden.
