# 11CX　単位表示と日本語入力 / Unit labels and IME fixes (UI-018)

操作パネルの数値出力で単位を入力します。**数値換算なし**の表示専用設定です。値 5 に mV を付けると「5 mV」、V に変えると「5 V」、消すと「5」です。小数桁を指定した場合も、単位は丸めた表示値の後ろに付きます。ゲージの指針や計算結果は変わりません。同じ出力での再実行には設定を引き継ぎ、ファイルには書き込みません。

日本語の変換中は単位を確定しません。操作パネルの文字列を全選択して変換を取り消したとき、再描画で元の文字が消える問題と、列挙の項目名を確定しても選択欄が古いままになる問題も修正しました。

On a numeric output, enter a unit on the front panel. **No numeric conversion** takes place. A value of 5 reads “5 mV”, then “5 V”, then “5” as you change and clear the label. The suffix follows any decimal formatting. The gauge needle and computed value stay unchanged. Settings follow the output object across runs and are excluded from saved files.

Composition previews do not commit units. Cancelling replacement of a selected front-panel string now preserves the original through redraw. Committing an enum item name refreshes the selection immediately.

## 検証 / Verification

`editor/test_units.py`, `editor/test_ime_cancel.py`, `editor/test_enumeration.py`

Linux Chromium の合成イベントと CDP で検証。Windows の実 IME は未確認です。Tests use synthetic events and Chromium composition commands on Linux. Native Windows IME remains unverified.
