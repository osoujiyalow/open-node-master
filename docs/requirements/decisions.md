# フェーズ1.6　正式要求の採用決定

[機能別要求仕様書](operation-specs.md) と [機能データ](feature-list.json) は同一の454件を定義する。[試験シナリオ](scenarios.md) と [日英対応の受入条件](../research/labview/phase16/text.md) も適用する。初回比較は変更前の調査記録とし、実装時は正式要求を優先する。採用は実装・実機試験の完了を意味しない。

## 11FJ後の追加決定　移行時の画面と操作

利用者の指定により、LabVIEW経験者が見慣れた画面構成と操作を標準表示で再現することを採用した。[移行UI要求](migration-ui.md)を既存454件に対する横断要件とする。機能IDと件数は維持し、画面の近さはシナリオ12で別に判定する。

## 適用範囲

[採用記録](../research/labview/phase16/review.json) の差異98件について、維持47件、拡張48件、変更1件、保留2件の判断を反映した。SIG-014は半周期差の元の符号を保持する。TYP-005の拡張精度とOBJ-009の特別なアクセス許可は対象外とし、暗黙の縮小や公開を禁止する。再調査6件もONMの合格条件を確定した。ERR-005の原因追跡はNIとの対応が未確認でもONMで要求する。

## 追加レビューに基づく改善

[追加の投稿・採用理由](additional-reviews.json) を記録した。利用者の相談を参考に独自の受入条件を設定した。

- [STR-015](https://forums.ni.com/t5/LabVIEW/Writing-to-a-file-in-RT/td-p/3844248)　テキスト書込時のOS依存の改行変換が議論された。セル内部のLFと行末CRLFを区別し、書込段階で二重変換しないことをバイト列で検査する。

- [ARR-012](https://forums.ni.com/t5/LabVIEW/Problem-with-Search-1D-Array-Function/m-p/3981403)　表示上は一致する浮動小数点値を検索できないとの相談を受け、格納値の完全一致であり許容差がないことを端子ヘルプに明示し、表示桁だけが一致する試験を追加した。

- [TIM-006](https://forums.ni.com/t5/LabVIEW/Format-Date-Time-String-Seconds-to-Date-Time-and-Format-to/td-p/2605139)　英国の夏時間切替時に実時間対象で日時表示が一致しないという相談を受け、指定時点の地域規則を適用し、同じ現地時刻が2度現れる場合もUTCオフセットを表示して区別できるようにする。

- [IDE-008](https://forums.ni.com/t5/LabVIEW/Search-and-replace-only-whole-strings/td-p/3870513)　文字列置換で $STEP1 の指定が $STEP10 にまで及んだとの相談を踏まえ、表示名や注釈の検索置換でも空白区切りの項目全体を一致条件に選べるようにする。

- [SIG-002](https://forums.ni.com/t5/LabVIEW/Get-Date-Time-In-Seconds-Function-Accuracy/m-p/1635590)　タイムスタンプを倍精度に変換すると精度が失われ得るとの指摘を踏まえ、開始時刻を整数秒・ナノ秒のまま保持し、各標本の相対時間だけをナノ秒に丸めて加える。大きなUnix秒でも1 ns差が残ることを試す。

- [IO-007](https://forums.ni.com/t5/LabVIEW/list-files-from-a-folder/td-p/4396045)　計測ファイル名の10が2より先になる相談を踏まえ、既定のUTF-8順を維持し、列挙後に連番を数値順に並べ替える手順と試験を追加した。

## 日本語ケース編集の必須条件

日本語の登録・クリック時の文字化けや応答停止を防ぐため、CTL-003、CTL-004、UI-005、EVT-007 に [試験11](scenarios.md) を適用する。IME候補の選択、確定後の切替、取消、再読込を独立して検証する。文字列キーは表示用ラベルと区別し、列挙分岐は項目IDを使用する。

参考となる [NI 2026 Q3の既知問題3970830](https://www.ni.com/en/support/documentation/bugs/26/labview-2026-q3-known-issues.html) はセレクタラベルの符号化と旧形式への保存に関するもの。クリック時の応答停止との因果関係は未確認。
