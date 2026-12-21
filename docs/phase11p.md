# 11P　日本語のケース編集 / Editing cases with an IME

既存の文字列や列挙名を選んで変換を始め、途中で取り消すと、Chromium では選択した部分だけが消えることがあった。選択範囲が変換取消で削除されたことを確認した場合、変換開始時の値と選択範囲を元の欄で復元する。確定した文字列や別の欄に移ったフォーカスは変更しない。

- 変換中に実行ボタンを押すと、フォーカス移動で変換が終わっても、そのクリックでは実行を開始しない。実行中の処理を停止する操作は受け付ける。
- 複数の欄で変換の開始と終了が前後しても、未確定の欄が残る間は実行を抑止する。編集欄の削除時はその欄だけを追跡対象から外す。
- キーを編集せずに適用した場合は元の CR、LF、CRLF を保持する。文字列ケースと列挙型ケースの出力型が混在する場合は適用前に診断する。

## English

Cancelling a replacement in Chromium can delete the selected text. The editor restores the original selection in its own field when it detects that deletion during cancellation. It leaves committed text and focus in other fields alone. A button press during conversion cannot accidentally start a run after focus changes. An active job can still be stopped.

The editor tracks each composing field separately. Unedited case keys retain their line endings. Invalid mixed output types are reported before applying changes.

## 確認手順 / Verification

`python3 editor/build.py` の後に `python3 editor/test_ime_cancel.py` と `python3 editor/test_case_integrity.py` を実行する。Windows 日本語 IME の実機試験は[シナリオ 11](requirements/scenarios.md)を参照。

The tests use offline Chromium and simulated composition events. Native Windows IME candidate selection and keyboard behavior require separate checks.
