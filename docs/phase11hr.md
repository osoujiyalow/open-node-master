# 11HR　パレットから分岐・手順・後始末へ配置する

[移行 UI 要求](requirements/migration-ui.md)と ED-001・003、CTL-003・005 に沿って、左のノード一覧から展開中の領域に基本演算や定数を置けるようにした。真偽分岐、文字列分岐、順次領域の手順と後始末が対象。

1. [練習例](audit/phase11hr/start.onm)を開き、文字列分岐の ＋ を押す。上部の選択欄に「停止」が表示される。
2. 左のノード一覧で「定数」を探し、白い枠内の右上にドラッグする。新しい定数 0 にフォーカスが移る。[追加後のファイル](audit/phase11hr/done.onm)も開ける。
3. 新しい定数は未配線なので、実行しても出力は 10 のまま。追加を 1 回の Undo で取り消せる。配置の調整は[ドラッグと Alt＋矢印](phase11hq.md)、入力の変更は[枠内配線](phase11ho.md)を参照。

![文字列分岐の右上に定数を置いた状態](audit/phase11hr/drop-ja.png)

- 拡大率やスクロール位置を考慮して、枠内の座標を求める。重なる場合は自動配置、端に近い場合は枠の内側に収める。追加後は段数に応じて自動配置の位置が変わることがある。
- 共有定義、変換中、実行中、配線中は追加しない。分岐や手順が未対応の種類を受け取った場合は定義を開くよう案内する。親の配線図に代わりに追加することはない。
- [日英の試験](../editor/test_region_drop.py)では、同じ位置に 2 回追加しても別 ID と別の配置を持つこと、保存・再読込、別版の保持、Undo・Redo、選択中の親の保護を確認した。Chromium のオフライン試験で IME イベントを模擬した。

## English

Drag a constant or a supported operation from the left palette into the white content area of a private branch, step or cleanup. The [example](audit/phase11hr/drop-en.png) adds an unwired zero and still returns 10. A conflicting position falls back to automatic layout. Undo removes one addition at a time.
