# 11DA　押しボタンと操作ロック / Momentary buttons and input locks (UI-002, UI-020)

操作パネルで `logic` を開き、真偽値 B をオフにしたまま「押している間オン」を押します。マウスのほか Space、Enter でも操作できます。重複押下は無視します。解放、取消、Esc、フォーカス喪失、無効化、画面再構築でオフに戻ります。

押しながら R を押すと入力を適用して一度実行し、B は今回だけオンになります。論理積は true で、通常の再実行では false に戻ります。他の入力の編集は通常どおり適用します。一時押下は履歴や保存に残さず、実行結果には該当する入力 ID を表示します。押しボタン単独では実行を開始しません。

「操作ロック」はこのスイッチと押しボタンを無効にし、外部からの値更新は引き続き表示します。ロックは画面上の操作に限り、実機保護や権限管理には使えません。

On the front panel, open `logic` and leave B off. Press Hold for ON with a pointer, Space or Enter. Repeated presses are ignored. Release, cancellation, Escape, focus loss, disabling and panel rebuild clear the press.

Press R while holding to apply inputs and run once with B on. AND reads true. A normal rerun returns false. Other pending edits apply as usual. The temporary press stays out of undo history and saved files. The result identifies the affected input IDs. Holding alone does not start execution.

Lock input disables the Boolean switch and button while external values remain visible. This is a local UI preference only. It provides no device protection or access control.

## 検証 / Verification

`python3 editor/test_hold.py` verifies both languages, single press and release notifications, pointer and keyboard cancellation, a real offline worker run, an ordinary rerun, external updates and clean history.
