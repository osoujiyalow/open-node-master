# 11L　UTF-8 とバイト列 / UTF-8 and bytes

## 操作例

`python3 editor/build.py` で作成した `target/ONM-Phase11EE.html` を開き、**utf8** を選んで実行する。CLI では `onm-cli run examples/utf8.onm` で同じ[グラフ](../examples/utf8.onm)を試せる。

入力 [65, 240, 159, 152, 128, 66] を UTF-8 として復号すると「A😀B」になる。文字数は 3、バイト数は 6。開始位置 1、個数 1 のとき、文字列からは「😀」、バイト列からは [240] を得る。「😀」を再符号化すると [240, 159, 152, 128]。単独の [240] は不完全な UTF-8 なので復号できない。

入力の 240 を 255 に変えると、復号ノードで `UTF8` と `byte=1` が表示される。不正な部分を置換したり、その前の文字だけを後続に渡したりしない。元の値に戻すと再実行できる。

| 操作 ID / Operation | 動作 / Behavior | 出力 / Output |
|---|---|---|
| utf8_encode | UTF-8 に符号化 / Encode text | u8[] |
| utf8_decode | 厳密に復号 / Decode strictly | String |
| text_slice | Unicode スカラー単位で抽出 / Slice by Unicode scalar | String |
| byte_slice | バイト単位で抽出 / Slice bytes | u8[] |
| scalar_count | Unicode スカラー数 / Count Unicode scalars | u64 |
| utf8_size | UTF-8 のバイト数 / Count encoded bytes | u64 |

切り出しの開始位置は 0 起点。開始位置・個数は u64 の定数などを接続する。末尾から 0 個は有効。範囲を超えた場合はエラー。結合文字は別々に数え、正規化しない。BOM と NUL は自動で追加・削除しない。バイト列は既存の u8 ベクトルで、最大 100 万要素。新しい 6 演算は形式 2 専用。既存の length と byte_length は従来の f64 出力を維持する。

## English

Run **utf8** in the offline editor, or use `onm-cli run examples/utf8.onm`. The sample decodes to A😀B, with three Unicode scalars and six bytes. Starting at position 1 and taking one unit yields 😀 for text or [240] for bytes. Encoding 😀 yields [240, 159, 152, 128]. Changing 240 to 255 in the input reports `UTF8` at `byte=1` with no partial output.

Use zero-based u64 starts and u64 counts. An empty slice at the end is valid. Out-of-range slices fail. Combining marks count separately. No normalization, replacement, BOM handling or automatic terminator changes the text. Byte vectors support up to one million elements. The six new operations use v2. Legacy length nodes retain f64 outputs.
