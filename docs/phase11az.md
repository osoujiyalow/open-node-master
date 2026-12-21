# 11AZ　条件付き収集を設定する / Set up conditional collection

[early_exit](phase11ax.md) のメイン画面で For またはその出力を右クリックし、「条件付きで数値を収集」を選ぶ。値を next、条件を done にして適用する。全履歴は [3, 4, 5] のまま、停止条件が真になる回の値 [5] が別に表示される。

- 単独で使う本体なら、選んだ内部ノードを必要に応じて本体の追加出力に登録する。公開範囲はプロジェクト内の呼び出し元で、ネットワークへの送信はない。
- 共有中の本体では既に利用できる出力から選ぶ。条件には真偽値、収集対象には通常の数値を使う。
- 同じ設定の収集ノードや表示器は再利用する。追加した配線と出力は一度で取り消せる。

In **early_exit**, right-click the main For or its output. Choose **Collect values conditionally**, select next as the value and done as the condition, then apply. The new display shows [5] beside the full history [3, 4, 5].

For a body used once, the command adds any required exports within the project. Shared bodies keep their current interface. Matching collectors and displays are reused. Undo restores the graph and its exports in one step.
