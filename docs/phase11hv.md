# 11HV　既存の処理を順次領域で囲む

[移行 UI 要求](requirements/migration-ui.md)の順次領域（CTL-005）を、配線済みの処理を囲んで作成できる。

## 足し算を手順 1 にまとめる

1. [練習用の図](audit/phase11hv/start.onm)を開いて実行する。表示器には 2 + 1 の結果 3 が出る。
2. 図の空白を右クリックし、[順次領域で囲む](audit/phase11hv/menu-ja.png)を選ぶ。下段の定数 1 と加算「次の値」を[一緒に囲む](audit/phase11hv/draw-ja.png)。定数 2 と表示器は枠の外に残す。選択済みならノードの右クリックからも同じ操作ができる。
3. 入力元が seed、出力が next であることを確認する。定数 one は手順内へ移るので、操作パネルからは編集できなくなる。パネルに残したい場合は取消を選ぶ。
4. 「順次領域を作成」を押して実行する。結果は 3 のままで、後続の表示器への接続も残る。[作成後の図](audit/phase11hv/done.onm)と比較できる。作成直後に Undo するとパネルの入力も元に戻る。

| 確認画面 | 作成した手順 |
|---|---|
| ![移動する定数と入出力](audit/phase11hv/dialog-ja.png) | ![作成後の順次領域](audit/phase11hv/done-ja.png) |

## 囲める範囲と確認結果

- 外から受け取る値の供給元と外へ渡す結果がそれぞれ 1 つの基本演算を対象とする。同じ入力元は複数回使える。数値、真偽値、文字列、数値配列を扱い、境界をまたぐ順序指定や未対応の演算などは確定前に知らせる。手順は 1 つで、後始末は追加しない。
- 親の出力 ID とラベルを引き継ぐ。新しい定義の ID は未解決の参照先とも重ならないようにし、入れ子が 32 段を超える作成は拒否する。
- [日英の操作試験](../editor/test_draw_sequence.py)では取消、IME イベント、Undo・Redo、保存と再読込、入れ子の境界を確認した。日英で保存した例がバイト単位で一致し、作成前後の図は Rust CLI でも 3 を返した。

## English

Open the [example](audit/phase11hv/start.onm), right-click blank space and choose [Draw sequence](audit/phase11hv/menu-en.png). [Enclose the constant 1 and the addition](audit/phase11hv/draw-en.png), leaving 2 and the display outside. [Check the input and output](audit/phase11hv/dialog-en.png). The constant named one will move off the panel. Choose **Create sequence**. The [new step](audit/phase11hv/done-en.png) still returns 3. Undo restores the panel input. This operation supports one external source and one outgoing value.
