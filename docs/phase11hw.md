# 11HW　配線図の順次領域に手順と後始末を追加する

[移行 UI 要求](requirements/migration-ui.md)と[順次領域の要求 CTL-005](requirements/operation-specs.md)に沿って、呼出元の配線図を見ながら手順を増やせる。

## 手順を 1 つ増やして後始末を付ける

1. [前回囲んだ足し算](audit/phase11hv/done.onm)を開き、「次の値」の右上の ＋ で手順一覧を開く。
2. 「＋ 手順を末尾に追加」を押す。手順 2 は手順 1 の結果 3 を受け取り、そのまま返す。「配線を表示」から[演算を追加](phase11hs.md)し、[返す値を指定](phase11hu.md)できる。
3. 「＋ 後始末を追加」を押す。右の緑の点線枠は元の入力 2 を受け取る。後始末の戻り値は結果に使わない。[保存例](audit/phase11hw/done.onm)を実行すると表示器に 3 が出る。作成直後の後始末には機器を停止する処理などは入っていない。

| 追加前 | 手順 2 と後始末の追加後 |
|---|---|
| ![手順 1 と追加ボタン](audit/phase11hw/start-ja.png) | ![通常手順と元の入力を受け取る後始末](audit/phase11hw/cleanup-ja.png) |

後始末は 1 つだけ追加できる。その後に手順を追加すると、後始末の直前に入る。通常手順の途中へ挿入する場合は、挿入位置の直前の手順を開き、定義画面の「＋ 手順」を使う。1 回の追加を Undo 1 回で取り消せる。

## 確認した範囲

[日英の操作試験](../editor/test_sequence_append.py)で数値の入力から文字列「測定開始」を返す例も実行し、次の手順の入力型が文字列、後始末の入力型が数値になることを確認した。[101 番目の手順](audit/phase11hw/page-ja.png)は次のページへ移動して選択される。参照先の欠落、定義数 256 件の上限、引数にできない型の場合は保存内容と編集履歴を変えない。32 段目の定義を開いて同じ深さの手順を追加できることも確認した。

## English

Expand **Next** in the [starting diagram](audit/phase11hv/done.onm). Choose [**+ Append step**](audit/phase11hw/start-en.png), then **+ Add cleanup**. The [second step](audit/phase11hw/cleanup-en.png) passes 3 through. Cleanup receives the original 2 and has no device actions. The result stays 3. Further steps go before cleanup. The overview follows the new step [across page boundaries](audit/phase11hw/page-en.png). To insert in the middle, open the preceding step and choose **+ Step** in its definition.
