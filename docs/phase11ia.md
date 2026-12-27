# 11IA　四則演算の入力端子と除算の誤配線

[端子配線・型検査 ED-004、ED-007 と除算 NUM-005](requirements/operation-specs.md)に沿い、配線図の四則演算ノードで入力の役割と要求型を確認できる。加減乗算では左の値・右の値、除算では被除数・除数を示す。接続した値の型は要求型と分けて表示する。

## 12 ÷ 2 で試す

1. [誤配線を含む練習例](audit/phase11ia/wrong.onm)を開き、除算の下側の入力端子にポインターを置く。要求型は数値だが、接続元「右」は文字列「停止」になっている。
2. 検証を実行する。数値 12 を渡す上側の配線はそのまま、下側の端子と配線に破線で型エラーを示す。診断には入力番号、接続元と行き先が含まれる。
3. 文字列を渡していた定数を数値 2 に変更し、もう一度検証する。[修正済みの例](audit/phase11ia/fixed.onm)で実行すると 6 を返す。CLI でも誤配線で TYPE、修正後に 6 を確認した。

![除数に文字列を接続したときの表示](audit/phase11ia/error-ja.png)

## 暗黙変換できないとき

除算は両入力を f64 で正確に表せる型に限って暗黙変換する。u8 は変換できる。i64 は値が 1 でも型全体の範囲を表せないため、明示変換が必要になる。PROMOTION の場合は両入力を組として強調し、両方の型を表示する。今回の変更は診断と表示が対象で、演算の結果や変換規則は変えていない。

[日英の端子試験](../editor/test_arithmetic_pins.py)では未接続・文字列の誤接続・数値への修正・実行・Undo を確認する。[診断の試験](../editor/test_wire_issue.py)では色と線種、診断対象と読み上げ用ラベルを照合する。音声読み上げソフトによる実際の発話は未確認。

## English

Hover over either arithmetic inlet to inspect its role, expected numeric type and connected type. Validate the [incorrect example](audit/phase11ia/wrong.onm) to highlight [only the text wire and divisor](audit/phase11ia/error-en.png). The [corrected example](audit/phase11ia/fixed.onm) returns 6. If the pair cannot be promoted without precision loss, the diagnostic identifies both types.
