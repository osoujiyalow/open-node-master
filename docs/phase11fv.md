# 11FV　配線の右クリックでプローブと停止点を設定 / Set probes and breakpoints directly on wires

配線図でデータ線を右クリックし、プローブまたはブレークポイントを設定します。対象は接続元のノードです。プローブは出力値を観測し、ブレークポイントはそのノードの実行前に停止します。右クリックで設定を解除することもできます。

分岐した線は同じ出力を共有します。複数の出力が交差する箇所では、接続元の ID を見て対象を選びます。候補が複数あるとき F9 は対象を決めません。手動で経由点を指定した線も選択できます。実行順序の線や接続先が未確定の仮線は対象外です。

Right-click a data wire to toggle a probe or breakpoint on its producer. A probe observes the output. A breakpoint pauses before the producer runs. Branches share one producer.

At crossings choose the source ID explicitly. F9 does not pick among multiple candidates. Manually routed wires are supported. Order links and drag previews are excluded.
