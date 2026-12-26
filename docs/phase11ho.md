# 11HO　分岐・手順・後始末の枠内で配線を直す

[移行 UI 要求](requirements/migration-ui.md)の CTL-003・005、ED-004・005 に沿って、展開した領域内で演算の入力をつなぎ直せるようにした。親の配線図を開いたまま作業できる。

## 文字列分岐で試す

1. [練習用ファイル](audit/phase11ho/text_branch.onm)を開き、実行する。キーは「停止」で、10 + 2 の結果は 12。
2. 文字列分岐の ＋ を押す。上部の選択欄に「停止」が表示される。表示を切り替えても、実行先は入力されたキーで決まる。
3. 加算を右クリックするか、フォーカスして Shift+F10 を押し、「入力 2 ← 旧値」を選ぶ。入力 1 は残る。
4. 定数 7 の右端から加算の左端の「2」へドラッグする。出力、入力の順にクリックしてもよい。端子の選択は Esc で取り消せる。
5. 実行すると 17 になる。接続と解除は別の編集なので、2 回の Undo で元に戻る。

![文字列分岐で 7 を加算の第2入力へ接続](audit/phase11ho/text_branch-ja.png)

## 順次領域で試す

[手順と後始末の例](audit/phase11ho/sequence.onm)を開き、順次領域を展開する。手順 1 の詳細で同じようにつなぎ直すと出力は 11 から 17 に変わる。元の例で後始末だけをつなぎ直すと、手順の結果 11 がそのまま返る。

![手順 1 の加算を配線し直した状態](audit/phase11ho/sequence-ja.png)

## 確認範囲

- 直接編集できるのは、表示中の定義をこの場所だけで使っている場合。[枠内で扱える演算](../editor/loop_input.js)の空き入力に接続する。出力指定、停止条件、収集の変更は含まない。
- i16 など枠内再接続の対象外となる入力があるときは、解除前に注意を表示する。配線を戻すには Undo または定義を開いて編集する。
- 接続後は入力先の子ノードへフォーカスを戻す。再描画でフォーカスが外れ、直後の Delete で選択中の親が消える現象を再現して修正した。
- [日英の試験](../editor/test_region_wiring.py)は同じ ID の異なる版を使い、真偽分岐・文字列分岐・手順・後始末で対象の版だけが変わることを確認する。型違い、共有、変換中、表示切替前の操作を拒否し、保存内容と実行結果、Undo と Redo を照合する。
- オフライン Chromium による試験。IME はイベントを模擬し、実機や Windows の候補ウィンドウは使わない。

## English

Expand the [branch](audit/phase11ho/text_branch-en.png) or [step](audit/phase11ho/sequence-en.png). Right-click Add or press Shift+F10 and disconnect input 2. Drag the output of 7 to input 2, or click the two pins in order. Running the selected branch or the edited step returns 17. Editing cleanup alone leaves the step result at 11. Shared definitions have no inline wiring controls.
