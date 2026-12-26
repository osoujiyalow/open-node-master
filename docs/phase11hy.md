# 11HY　枠で表示しているケースのキーを編集する

[移行 UI 要求](requirements/migration-ui.md)の文字列分岐（CTL-003）と[シナリオ 11・12](requirements/scenarios.md)に対応。分岐表の別ページに同じ処理を参照するキーがいくつもあるとき、表示中のキーを直接開ける。

## 「停止」を「測定終了」に変更する

1. [24 キーの練習例](audit/phase11hy/start.onm)を開き、「操作別の処理」を展開する。右矢印で 2 ページ目へ進み、上部で 23 番の「停止」を選ぶ。
2. 「キー編集」を押す。分岐表の 2 ページ目が開き、3 行目の「停止」が選択される。既定の分岐にはキーがないため、このボタンは使えない。
3. 「測定終了」と入力し、変換を確定してから「適用」を押す。プレビューは[変更したキー](audit/phase11hy/done-ja.png)を表示する。操作パネルの入力は「測定開始」のままなので、実行すると「測定中 / Running」と数値 12 が返る。[変更後の図](audit/phase11hy/done.onm)でも試せる。
4. 適用直後に Undo で元の分岐表に戻せる。既存の「測定開始」に改名しようとすると[重複の診断](audit/phase11hy/duplicate-ja.png)が出て、変更した行で修正できる。取消なら図に反映されない。

| 枠の上部でキーを選ぶ | 選択したキーを編集 |
|---|---|
| ![停止をプレビュー](audit/phase11hy/card-ja.png) | ![2ページ目の3行目を選択](audit/phase11hy/open-ja.png) |

## 確認した範囲

[日英の試験](../editor/test_branch_focus.py)で前後両方のページとの重複、変換中の適用防止、取消、改名、Undo、数字のキーへの改名に伴う並べ替え、対象を削除したときの既定表示を確認した。検査中に表示対象が変わった場合は書き込みを拒否する。保存ファイルにはプレビュー位置を記録しない。試験は Linux のオフライン Chromium で入力変換を模擬した。Windows の日本語 IME 実機試験は別途必要。

## English

In the [example](audit/phase11hy/start.onm), expand the text branch, go to page two and [preview key 23](audit/phase11hy/card-en.png). **Edit key** opens the [matching row](audit/phase11hy/open-en.png). Change 停止 to 測定終了 and apply. The [preview follows the edited key](audit/phase11hy/done-en.png), while the wired input stays 測定開始. A [duplicate](audit/phase11hy/duplicate-en.png) keeps the edit open. Cancel discards the draft.
