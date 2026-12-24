# 11CZ　入力範囲と補正通知 / Input bounds and corrections (UI-001, UI-019)

操作パネルで数値の「入力範囲」を開き、下限と上限を入力します。両欄を空にすると指定を解除します。この範囲は操作パネルの各入力に対する一時設定で、保存ファイルや実機の保護設定にはなりません。

- 既定は範囲外の値を拒否します。端点は許可し、上下限が同じ場合はその値だけ許可します。
- 「端点に補正」を選ぶと、例えば 0 ～ 10 で −20 を入力したとき、0 を適用して元値と補正値を表示します。
- 型の範囲外、数値以外、上下限の逆転、片側だけの指定は補正時も拒否します。どれか一つでも不正なら他の入力も確定しません。適用した変更はまとめて元に戻せます。

Open Input range on a numeric control. Enter both bounds or clear both to disable. Bounds apply to this front-panel control in the current session. They are excluded from saved files and do not provide equipment protection.

- Reject is the default. Both endpoints are included. Equal bounds admit one value.
- Choose Clamp to replace an out-of-range value with the nearest endpoint. For example, applying −20 with bounds 0 to 10 reports the original and the corrected value 0.
- Invalid literals, values outside the declared type, reversed bounds and missing bounds fail even in clamp mode. All fields must validate before any edit commits. Undo restores the group together.

## 精度と試験 / Precision and tests

整数型は BigInt で比較します。f32 の隣り合う値の中点に二重丸めが起き得る場合は元の十進入力と厳密な中点を比較します。表の表示にも同じ処理を使います。

Typed integers use exact comparisons. At a potential binary32 double-rounding boundary, the original decimal is compared with the exact midpoint. Table formatting shares the same parser.

`python3 editor/test_range.py` covers i8, u64, f32, invalid settings, atomic apply and undo in both languages.
