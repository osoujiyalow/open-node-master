# 11CA　分岐表の編集 / Edit branch mappings

1. `conditional_regions` の「操作別の処理」をクリックし、右の「分岐表を編集」を開きます。
2. 「＋ キーを追加」で「再開」と入力し、変換を確定します。分岐先は start @1 を選び「適用」を押します。
3. 「操作」の文字列定数を「再開」に変更して実行します。状態が「測定中 / Running」になります。

Open **conditional_regions**, select **Command handler** and choose **Edit branches**. Add the key 再開 and choose start @1. Apply, then set the Command constant to 再開 and run. Status should show 測定中 / Running.

真偽分岐には真と偽の2行があります。文字列分岐は1ページ20件と既定行を表示します。空白、空文字、結合文字、改行を区別します。CR を含む既存のキーは改行を維持するため JSON の引用符付きで編集します。変換中は適用、削除、ページ移動を保留します。

Boolean branches have two rows. Text branches show 20 keys per page plus a required default. Empty strings, whitespace, combining characters and newlines are significant. Keys containing CR use quoted JSON to preserve line endings. Apply, delete and paging are blocked during IME composition.

すべてのページを検査し、重複キーがあれば該当行に移動します。保存と型の検査は実行を伴いません。失敗時は編集前の表と履歴が残ります。既存エラーのある下書きでは、呼び出し元を検査できないサブグラフ内の戻り型変更を拒否します。

Validation checks every page and focuses duplicate keys. Save and type checks run without executing the graph. Errors leave the original mapping and history intact. In incomplete drafts, nested result type changes are blocked when callers cannot be checked.

この版は既存ノードの編集に対応します。パレットからの新規作成は未対応です。
This version edits existing nodes. Palette creation is pending.
