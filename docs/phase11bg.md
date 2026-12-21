# 11BG　枠内の数値定数を直接編集 / Edit numeric constants inside loops

[early_exit](../examples/early_exit.onm) で For を展開し、値 4 の定数の鉛筆を押す。しきい値を 5 にして適用すると、次の実行では履歴が [3, 4, 5] から [3, 4, 5, 6] になる。取り消し 1 回で元に戻せる。定数の本体を押すと従来どおりループ内の編集画面が開く。

直接編集はメイン画面にある For と While のうち、本体を他で使っていない場合に利用できる。型は変わらない。共有本体と入れ子では本体の編集画面を使う。

Expand the For loop in **early_exit**. Choose the pencil on the constant 4, change the threshold to 5 and apply. Run to see [3, 4, 5, 6] instead of [3, 4, 5]. One undo restores the original threshold. Clicking the node itself still opens the loop editor.

Direct editing preserves the numeric type. It is available for top-level For and While loops whose body has only one caller. Use the body editor for shared or nested loops.

通常の数値は f64 で、大きな整数を丸める場合がある。例えば 9007199254740993 を正確に保存したい場合は、あらかじめ本体の編集画面で i64 または u64 の定数を用意する。

An ordinary number uses f64 and can round large integers. For exact values such as 9007199254740993, first create an i64 or u64 constant in the body editor.
