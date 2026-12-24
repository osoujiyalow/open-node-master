# 11EM　表示言語を切り替えても下書きを維持 / Keep text case drafts across languages

文字列ケースの編集中に日本語と英語を切り替えても、キー、出力値、既定値、追加・削除した行、現在のページを保持します。インスペクターではラベルと先行ノードの入力も維持します。未完成のJSONもそのまま残り、切り替えだけではプロジェクトに反映されません。

日本語の変換が終わる前に言語ボタンを押した場合は、そのクリックで切り替えません。確定後にもう一度押します。下書きの引き継ぎは同じ編集画面での言語切り替えに限ります。別の文書に移る前に「適用」を押してください。

Switching languages during text case editing preserves keys, output drafts, fallback, added or deleted rows and the current page. The inspector also retains the label and predecessor field. Incomplete JSON stays editable. Switching never applies a draft.

A click that ends composition does not also change language. Click again after committing text. Drafts are reused only during a language switch in the same editor. Apply before leaving the document.
