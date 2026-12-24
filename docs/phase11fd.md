# 11FD　実行結果を回帰比較に取り込む / Compare values from the latest run

1. 例の early_exit を実行し、ツリーから「回帰比較」を開きます。
2. 「前回の実行結果」で history を選択し、「実測値にコピー」を押します。反復履歴の `[3,4,5]` が入ります。
3. 基準値に `[3,4,6]` を入れ、許容差を両方0にして比較します。0から数えた位置2で実測値5と基準値6の違いが表示されます。

有限な数値は1件の配列として扱います。数値配列は空列を含め5万件までが候補です。文字列、真偽値、型付きベクトル、テンソルは変換しません。選択だけでは入力欄を変更しません。コピーするとその欄を置き換え、前の比較結果を消去します。[比較用JSON](phase11fb.md)全体で1 MiBが上限です。

Run early_exit and open Regression. Choose history under Last run output and copy it to measured. Compare against `[3,4,6]` with both tolerances at zero. The only difference is the final sample at index 2, with reference 6 and measured 5.

A finite scalar becomes a one-element array. Plain numeric arrays up to 50,000 elements, including empty arrays, are available. Strings, booleans, typed vectors and tensors are excluded. Selecting an output leaves the fields intact. Copying replaces the selected field and clears the previous verdict. The [comparison request](phase11fb.md) must fit in 1 MiB. Copying and comparing do not run the graph.
