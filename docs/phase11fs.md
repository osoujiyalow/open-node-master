# 11FS　循環経路を配線図で確認 / Highlight detected cycles on the diagram

「循環経路」を開いて検査し、「接続先へ」を選ぶか一覧を閉じます。各グラフで検出した1経路を赤い長短の破線で示します。入力端子の説明では、該当する番号と接続元・接続先を確認できます。入力配線と先行ノードの指定は区別します。自己参照の先行線はカードの外側を回ります。

同じ出力が複数の入力に届く場合も、検査が特定した入力だけを強調します。編集・Undo・Redo・読込や次の検査開始で古い印を消します。検査は実行を伴いません。表示対象は検査が返した経路に限られ、すべての循環の列挙や型エラーの表示は含みません。

Open Cycle paths, wait for inspection and choose Go to target or close the list. One detected path per graph is marked with red dash-dot lines. A marked input identifies its slot, source and target. Order links are distinct from data links. A self-dependency goes around the card.

Only reported slots are marked, even with a repeated source. Edits, undo, redo, loading or starting a new inspection clear stale marks. Inspection runs no graph. It does not enumerate all cycles or diagnose type errors.
