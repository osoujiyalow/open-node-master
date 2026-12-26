# 11HS　枠の内側を右クリックして追加する

[移行 UI 要求](requirements/migration-ui.md)と ED-001・CTL-001〜003・005 に沿って、展開中の枠内で使える操作をその位置から選べるようにした。For、While、真偽分岐、文字列分岐、順次領域の手順と後始末が対象。

1. [練習例](audit/phase11hr/start.onm)の文字列分岐を ＋ で展開する。「停止」を表示したまま白い領域の右上を右クリックする。
2. [枠内のパレット](audit/phase11hs/palette-ja.png)には呼出元と定義の ID・版が表示される。「定数」と入力し、変換を確定してから候補を選ぶ。矢印と Enter でも選べる。
3. 右クリックした位置に定数 0 が追加される。未配線なので実行結果は 10 のまま。位置の調整と重なりの扱いは[ドラッグ追加](phase11hr.md)と共通。1 回の Undo で取り消せる。

| 日本語 | English |
|---|---|
| ![定数と演算の一覧](audit/phase11hs/menu-ja.png) | ![Add inside](audit/phase11hs/menu-en.png) |

## 操作対象の保護

- 枠内には定数と対応する基本演算だけを表示する。親画面の全選択や枠の作成は含まない。共有定義は枠内から編集しない。枠を開き直した場合や表示中の分岐が変わった場合、以前のメニューからは追加しない。
- ノードと入力配線を右クリックした場合はそれぞれの既存メニューを優先する。実行順の線や参照先が欠けている線上は空白として扱わない。
- 検索欄と候補ボタンのどちらでも Esc で取り消すと、枠の追加ボタンにフォーカスが戻る。続けて Delete を押しても選択中の親を消さない。日本語の変換中は候補を実行しない。
- [日英の試験](../editor/test_region_palette.py)はオフライン Chromium で変換イベントを模擬する。全角英字の検索はパレット内だけで正規化し、保存される分岐キーは変更しない。

## English

Right-click empty space inside a private expanded region. Check the target ID and version in the [local palette](audit/phase11hs/palette-en.png), then search for a constant or a supported operation. Esc cancels and returns focus to the frame. The wire and node menus remain separate.
