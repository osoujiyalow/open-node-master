# 11DB　入出力タブ / Front panel tabs (UI-011)

操作パネルの初期表示では入力と出力を両方表示します。「タブ表示」で片方ずつ表示できます。タブの選択だけでは入力の適用や実行は行いません。タブを選択した状態で左右キー、Home、End が使えます。もう一度「タブ表示」を押すと両方表示に戻ります。

`waveform` の振幅に 8 を入力し、出力を見てから入力に戻ると 8 が残ります。非表示の入力が不正なまま適用した場合は、入力タブへ戻り、該当欄にフォーカスを移します。変換中の切替は抑止します。表示方式は操作中のプロジェクトに紐付き、ファイルに記録しません。

The front panel shows both inputs and outputs by default. Choose Tabs to show one page at a time. Use Left, Right, Home or End with a tab focused. Selecting a page keeps the actual controls alive without applying changes or running the graph. Choose Tabs again for the combined view.

Enter 8 for the amplitude in `waveform`, visit Outputs and return to Inputs to see the draft preserved. If a hidden input fails validation, its page is revealed and the invalid control receives focus. Switching is suppressed during IME composition. Layout preferences are local to the open project object and excluded from the saved file.

## 検証 / Verification

`python3 editor/test_panel_tabs.py` checks empty pages, unknown IDs, both languages, draft retention, keyboard navigation, IME guards, error recovery, execution and undo.
