# 11HE　枠内の接続元が見つからないとき / Missing input sources

ループ・分岐・順次領域の内部配線で、接続元の ID は残っているのに該当するノードがない場合、入力側に短い赤い破線を表示します。線またはノードにポインターを合わせると、入力番号と元の ID が読めます。キーボードでノードにフォーカスしたときの読み上げ用の説明にも同じ情報を含めます。

例えば「差」の入力2が「測定値」を参照する場合、親の配線図に「測定値」があっても、今の定義の中に存在しなければ警告します。空けてある入力や実行順の指定はこの警告の対象外です。表示だけで接続を補ったり、元の ID を消したりしません。内部を開き、接続先の端子を確認してから配線を直してください。

## English

A short red dashed stub indicates a nonempty input reference with no source in the displayed definition. Hover over the stub or inspect the node label to find the input number and missing ID. Empty inputs and run-after references are excluded. The preview leaves the document unchanged.

[日英の試験 / Regression test](../editor/test_inner_missing.py) · [型の確認 / Input types](phase11hd.md)
