# 11GZ　分岐の枠内で定数を編集 / Edit a constant inside a branch

真偽分岐・文字列分岐を展開し、表示したい分岐先を選びます。定数の鉛筆を押すと、親の配線図を開いたまま値を変更できます。適用するときは選んだ定義の定数だけを更新します。「測定開始」を表示して編集しても、入力が「停止」なら実行されるのは「停止」の分岐です。変更は1回で取り消せます。

同じ定義を複数のキーや別の呼び出し元で共有している場合は、内部の鉛筆を表示しません。上位の定義が共有されている場合も同様です。適用時にも参照先と版を再確認します。変換中は開く・適用などの操作を抑止します。

Expand a Boolean or text branch and use the pencil beside a constant. Only the previewed definition changes. The wired value still selects the branch at runtime. Undo reverts the edit in one step. Inline editing requires an unambiguous, unshared path to the definition, rechecked when applying. Composition blocks the edit until input is committed or cancelled.

保存、デバッグ停止、別ノードの実行エラーの後も、分岐を選び直さずに編集を再開できます。実行中の編集ボタンは無効です。

After saving, stopping the debugger or handling a run error, editing becomes available again without reselecting the branch.
