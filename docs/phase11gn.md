# 11GN　ケース編集後に表示を復元 / Restore the selected case after editing

展開した文字列ケースで「ケースを編集」を選び、キーや値を変更して適用すると、配線図の同じ場所に戻ります。選択していた行の名前を変更した場合は変更後のキーを表示します。前の行を削除しても別の行には移りません。選択した行を削除した場合は既定値へ戻ります。

左矢印での取り消しでは下書きを破棄し、元のキーとプレビューに戻ります。長いキーや出力のスクロール、配線図の表示位置と倍率も復元します。入力変換中は適用や復帰を行いません。重複キーのエラーでは入力中の行を編集し続けられます。

After editing an expanded text case, Apply reopens the same row at the original diagram position. Renaming the row or removing a preceding row keeps the correct selection. Removing the selected row returns to the default.

Back discards the draft. The key and output preview retain their scroll positions, and the diagram retains its pan and zoom. Apply and Back are blocked during composition. Duplicate keys keep the form open for correction.

日英の Chromium で 200 件と 203 件のケースを使い、ページをまたぐ編集と CRLF・LF の区別、CDP による変換・確定を検証しました。実機の日本語 IME は未確認です。

The bilingual Chromium test covers 200 and 203 entries, pagination, distinct CRLF and LF keys and simulated CDP composition. Native IME validation is pending.
