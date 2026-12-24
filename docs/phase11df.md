# 11DF　別ウィンドウの出力モニター / Detached output monitor (UI-022)

操作パネルの「出力を別画面で表示」で、メインの表示端子を読み取り専用の別ウィンドウに表示します。ブラウザーが開くのを止めた場合は、このページのポップアップ設定を確認してください。

- モニターには実行セッション ID、状態、実行後の出力値のプレビューを表示します。大きな値は省略します。連続収録の途中経過は元画面のグラフで確認できます。
- 配線図に戻っても表示を更新します。端子は配列順や表示名に依存せず ID で追跡し、参照が切れた部品だけを無効にします。端子の追加後は同じボタンで表示一覧を更新できます。
- モニターを閉じても処理は継続します。別プロジェクトの同じ ID と混ざらないよう、プロジェクトを読み替えるとモニターを閉じます。実行や停止は元画面で行います。

Use Open monitor on the front panel. Allow popups for the page if needed. The read-only window shows the session ID, state and compact completed results for main-graph displays. Large values are abbreviated. Live acquisition traces remain on the original screen.

Bindings follow terminal IDs across reordering and renaming. A missing or ambiguous terminal disables only its own row. Use Open monitor again to refresh the list after adding outputs. Closing the monitor leaves the worker running. Loading another project closes the monitor to avoid reusing unrelated IDs. Run and stop controls remain in the main window.

## 検証 / Verification

`python3 editor/test_panel_mirror.py` checks p2 = 9, language changes, missing bindings, distinct session IDs and closing the monitor during a simulated 400-sample acquisition without replacing or stopping the worker.

通常実行は R、デバッグ実行は D のセッション ID を表示します。デバッグ一時停止から再開・完了まで同じ ID を維持します。Normal runs use R IDs and debug runs use D IDs. The debug session stays the same across pause, resume and completion.
