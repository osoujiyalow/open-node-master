# 11BX　接続前の表示 / Connection hints

例 `early_exit` の For を展開し、反復番号 i の出力から「停止条件」にドラッグします。数値を停止条件には使えないため、真偽値が必要と表示されます。押したまま「次回値」に移動すると「離して接続」に変わります。Esc で取り消せます。

Expand the **early_exit** For loop. Drag the iteration index i to **Stop**. The hint explains that a Boolean is required. Move to **Next** without releasing to see **Release to connect**. Press Escape to cancel.

| 表示 / Display | 意味 / Meaning |
|---|---|
| 青 / Blue | 接続候補 / Candidate connection |
| 赤の破線 / Dashed red | 型の不一致や循環など、接続できない理由 / Reason, such as a type mismatch or a cycle |
| 灰 / Gray | すでに同じ出力に接続済み / Already connected |

端子を移るたびに接続条件を調べ、編集履歴とプロジェクトは変更しません。離したときに再検査し、保存容量も確認します。上限を超えると変更されません。
Each target change checks the proposed connection without editing the project or history. Release rechecks the connection and checks the project size. Oversized edits are refused.
