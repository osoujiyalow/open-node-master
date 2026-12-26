# 11FW　算術演算の型エラーを入力ごとに表示 / Identify incompatible arithmetic inputs during validation

「検証」で加算・減算・乗算の入力型が最初のエラーになったとき、該当するデータ線を赤い破線で示します。端子に合わせると入力番号と理由を読めます。文字列などの数値以外の入力だけを示し、両方の数値を損失なく表せる共通型がない場合は両方を示します。修正してから再度検証してください。

対象のサブグラフは ID と版の両方で特定します。別の定義にある同名ノードは強調しません。編集、Undo、Redo、再読込で前の診断を消します。文書を実行せずに Rust の検証器から情報を取得します。既存の CLI の検証とファイル形式は変更しません。

Choose Check. When the first validation failure concerns input types on Add, Subtract or Multiply, red dashed lines identify the affected inputs. Hover over a marked pin for its slot and reason. Non-numeric operands are marked individually. If two numeric types have no lossless common type, both are marked. Check again after repair.

The graph ID and version scope the issue. Edits, undo, redo and reload clear earlier marks. The internal editor-check-ui command obtains details from the Rust validator without executing the graph. Existing CLI validation and document formats are unchanged.
