# 11CV　RGBA8 画像表示 / RGBA8 image viewer (UI-016)

`rgba` を操作パネルで実行し、「画像を表示」を選びます。バイト列と u8 配列の両方で、上段は赤・青、下段は透明な赤・半透明の赤です。背景を黒にして「表示に適用」を押すと、右下は RGB (128, 0, 0) になります。

左上から行順に 1 画素 4 バイトの乗算前 RGBA を読み、各色を不透明背景に合成して最近接整数に丸めます。正方形に収まる場合はその寸法を初期値とします。幅と高さは正の整数です。100 万バイトを上限とし、寸法と長さが一致しなければ前の画像を保持します。長い辺は 8192 画素ごとに分割し、極端に細長い場合はスクロールして確認できます。表示設定は保存ファイルや実行結果に影響しません。

Run `rgba` on the front panel and choose Image. Both the byte string and u8 vector show red and blue above transparent and translucent red. Apply a black background to see RGB (128, 0, 0) at bottom right.

Pixels are straight RGBA8, row by row from the top left. Each component is rounded to the nearest integer after compositing over opaque RGB. A square is suggested when possible. Enter positive integer dimensions matching the input, up to one million bytes. Invalid settings retain the prior image. Thin strips use scrollable tiles of at most 8192 pixels per side. View settings leave the project file and raw result unchanged.

## 検証 / Verification

`python3 editor/test_rgba.py` で日英表示、全 256 階調のアルファ、縦横比、入力不変、長さ不一致、分割境界を確認します。Checks both languages, all alpha levels, aspect ratio, immutable input, length errors and tile boundaries.
