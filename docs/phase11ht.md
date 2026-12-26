# 11HT　入力端子でサブグラフの期待型を確認する

[移行 UI 要求](requirements/migration-ui.md)と SUB-003・011 に沿って、サブグラフ呼出の入力端子にマウスを合わせると、呼び出す版で宣言した型が分かるようにした。読み上げ用ラベルにも同じ情報を含める。

[入力 8 に補正値を足す例](audit/phase11ht/call.onm)で、呼出ノードの左側の 2 端子に順にマウスを合わせる。最初の端子は「試料」で期待型は f64、必須。次の「補正」は f64、任意、既定値 0。実行すると 8 が返る。右クリックからは引き続き端子ヘルプを開ける。

| 入力側の状態 | 確認できる内容 |
|---|---|
| 必須入力を外した | 未接続・期待型・必須の表示。未接続の印も残る |
| 任意入力を外した | 未接続・期待型・任意・既定値の表示 |
| f64 の入力に文字列を接続した | 接続元の「文字列」と入力側の「期待型 f64」を併記。配線色は文字列のまま |
| 同じ定義 ID の別の版を呼び出した | 呼出先の版と入力番号で解決した宣言型 |

型名は[端子ヘルプ](../crates/onm-sdk/src/help.rs)と共通の表記を使う。宣言が不明なときに接続元の型で補わない。[日英の試験](../editor/test_call_type_hint.py)では、ホバー表示と読み上げ用ラベル、実際の配線色を照合し、表示だけで実行が始まらないことを確認した。スクリーンリーダーによる実際の音声出力は未確認。

## English

Hover over a subgraph input to see its declared type, name, direction and whether it is required or has a default. The wire color still represents the source. For example, a text wire into a numeric input shows both **Text** and **Expected f64**. Hovering does not execute the graph.
