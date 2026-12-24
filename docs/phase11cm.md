# 11CM　サブグラフ内のループ定数 / Loop constants in subgraphs

## 日本語

呼び出し先のサブグラフで For または While を展開し、定数の鉛筆ボタンを選びます。編集画面には現在のサブグラフ名、版、ループ ID、定数 ID が表示されます。数値、真偽値、文字列、一次元数値配列を扱えます。確定した変更は1回の「元に戻す」で戻せます。

メインから本体までの各定義を呼び出す箇所が一つの場合に限り使えます。本体や上位の定義を共有する場合、参照が循環している場合、ID や版の組み合わせが曖昧な場合は鉛筆を表示しません。確定時にも同じ経路と対象を確認します。

## English

Expand a For or While in a subgraph and select the pencil on a number, Boolean, string or numeric array. The dialog identifies the containing definition and version, loop and literal. One undo restores the previous value.

Every definition on the path to main must have a single incoming reference. Shared ancestors, disconnected cycles and ambiguous identities disable the shortcut. The editor checks the target and path again on apply.

`python3 editor/test_loop_constant.py`
