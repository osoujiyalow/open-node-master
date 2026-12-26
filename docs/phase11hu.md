# 11HU　分岐と手順の出力を枠内で変更する

[移行 UI 要求](requirements/migration-ui.md)の CTL-003・005、ED-004 に沿って、展開中の領域から外へ渡す値を選べるようにした。出力に指定したノードには「出力」と表示される。

## 文字列分岐で試す

1. [元の分岐](audit/phase11ho/text_branch.onm)を実行すると「停止」が選ばれ、出力は 12 になる。文字列分岐を展開する。
2. 定数 7 の右側の出力端子を押す。右上に現れる「出力に指定」を押すか、端子からそこまでドラッグする。
3. 加算の入力線は残り、「出力」の印が定数 7 へ移る。実行すると 7 が返る。[保存した例](audit/phase11hu/text_branch.onm)で確認できる。操作直後の Undo 1 回で加算を返す元の状態に戻る。

| 出力端子を選んだ状態 | 出力の変更後 |
|---|---|
| ![右上の出力に指定](audit/phase11hu/text_branch-ja.png) | ![定数が主出力になった状態](audit/phase11hu/text_branch-ja-done.png) |

## 順次領域で試す

[元の手順](audit/phase11ho/sequence.onm)を開き、手順 1 の詳細で [出力端子を選ぶ](audit/phase11hu/sequence-ja.png)。同様に [定数 7 を出力に指定](audit/phase11hu/sequence-ja-done.png)すると、11 から 7 に変わる。[保存した手順](audit/phase11hu/sequence.onm)も確認できる。後始末の戻り値は本処理の結果に使わないので、この操作は出さない。

## 対象と保護

- 表示中の定義が単独で使われている場合に、現在の主出力と同じ型の端子を指定できる。[枠内配線](phase11ho.md)で型を確定できる数値・真偽値・文字列・数値配列を扱う。入力と出力の型が違う手順でも、変更前の出力型を基準にする。
- [日英の試験](../editor/test_region_output.py)でクリックとドラッグ、保存、実行、Undo・Redo、共有、IME イベント、表示中の版の切替、未完成の式、追加出力との重複、変更後の Delete を確認した。主出力を切り替えても、既存のノードを削除したり、未使用の処理が実行されないことを保証したりはしない。

## English

Select an output pin in a private [branch](audit/phase11hu/text_branch-en.png) or [step](audit/phase11hu/sequence-en.png). Click **Set output** or drag the pin there. The [branch](audit/phase11hu/text_branch-en-done.png) and [step](audit/phase11hu/sequence-en-done.png) now return 7. The new result must have the previous output type. Cleanup has no such control.
