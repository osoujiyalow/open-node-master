# Phase 6　ローカル MCP 連携 / Local MCP

ONM のエディターは引き続きオフラインで動く。MCP 対応ホストから保存済みのプロジェクトを操作するには、別プロセスの Rust 版 `onm-mcp` を使う。逆方向に外部ツールの候補を調べる場合は [Python クライアント](mcp-client.md) を使う。

Open the generated ONM HTML file, choose EN and open MCP. Enter the absolute paths of the trusted onm-mcp executable and a saved project. Select Read, generate JSON and copy the entry into a compatible stdio host. Try “Inspect the graph, explain the wiring and validate it.” The browser only generates configuration. The host starts the server. Each launch loads a fresh snapshot at revision 0. Review any saved copy before authorizing a new run.

## Windows で試す

1. 配布 ZIP を展開する。ソースから作る場合は下記のビルド手順を使う。
2. ONMのHTMLファイルを開き、上部の「MCP」を選ぶ。サーバー実行ファイルに `onm-mcp.exe`、プロジェクトに `examples\bilingual.onm` をそれぞれ絶対パスで指定する。編集中の画面を渡すには先に保存する。
3. まず読取だけにチェックを入れる。「設定を生成」で内容を確認し、対応ホストの設定に onm エントリーを追加する。既存の設定を上書きしない。ホストにより設定の書式は異なる。HTML 単体ではプロセスを起動しない。
4. ホストから「onm_inspect と onm_validate で、補正後の値までの配線と検証結果を日本語で説明して」と頼む。数値を知るには実行許可が別途必要。
5. 編集を試すには編集権限と、信頼できるフォルダー内の新しい出力ファイルを設定して再接続する。下の変更案をプレビューし、内容を確認して適用、保存する。保存したコピーをエディターの「開く」で確認できる。

## 公開ツールと権限

| 設定 | ツール | 引数と動作 |
|---|---|---|
| --read | onm_inspect | `{}` でメイン、サブグラフ、ID、ラベル、演算と配線を取得。定数・ケースの値、引数の既定値、収録計画、layout は除外 |
| --read | onm_validate | `{}` で実行せずに整合性を確認。失敗時は診断コードと日英いずれかの説明を返す |
| --edit | onm_preview | revision と changes を複製に適用し、全体を検証。元の版を維持 |
| --edit | onm_apply | 同形式で検証成功時だけメモリー上の版を進める。プレビューは任意 |
| --read と --edit | onm_positions | 現在の revision を指定し、現存ノードの保存済み x・y だけを取得 |
| --edit | onm_undo | revision を指定し、確定した最後の一括編集を取り消す |
| --edit と --output | onm_save | `{"revision":1}` などで現在版を指定。起動時指定の新規ファイルへ v2 形式で一度保存 |
| --run-revision 0 | onm_run | `{"revision":0}` で起動時の版を実行。表示ノードの出力のみ返す。編集後は拒否 |

全ツールが初期状態で無効。ツール一覧は許可に応じて絞り、直接呼び出されても権限を検査する。成功時は revision を含む構造化結果、処理エラー時は isError と JSON テキストを返す。版の競合時は最新の配線を読み、変更内容を再検討する。

### サンプルで 42 を 45 に変更する

下の引数を onm_preview と onm_apply に順番に渡す。補正値 5 の定数を追加し、加算の第2入力を差し替える。onm_save に `{"revision":1}` を渡す。コピーを確認してから別セッションで実行すると 20 × 2 + 5 で 45 になる。原本は変わらない。

```json
{
  "revision": 0,
  "changes": [
    {"op":"add","node":{"id":"extra","label":"追加補正","op":{"constant":5}}},
    {"op":"connect","id":"corrected","index":1,"source":"extra"}
  ]
}
```

対象は既定でメイン。サブグラフの場合は revision と同じ階層に `"scope":{"id":"対象ID","version":1}` を指定する。1回の変更は1グラフの1～256操作。add、remove、move、connect、disconnect、set_constant、set_label、set_after に対応。入力位置は 0 始まりで、connect は差替えか末尾追加、disconnect は後続入力を前に詰める。削除時の参照修正も同じ変更に含める。削除や配線変更時には対象の配置・経路も更新する。サブグラフ定義の新規作成はエディターで行う。

## 11J　ノード移動と取消 / Move and undo

1. `--read --edit` で配置を保存した文書を開き、`onm_positions` に `{"revision":0}` を渡す。座標は `positions.main` またはサブグラフの版別キーに入る。定数・注釈・その他の配置属性は返さない。
2. 例として voltage が (20, 40) にある場合、次の変更を `onm_preview`、`onm_apply` の順に送ると (35, 28) になる。プレビューは版を進めない。

```json
{"revision":0,"changes":[{"op":"move","id":"voltage","dx":15,"dy":-12}]}
```

3. `onm_undo` に `{"revision":1}` を渡すと、位置が元に戻って版は 2 になる。実行許可は再発行されず、すでに保存したコピーも変わらない。履歴が空なら `undone:false` を返して版を維持する。

自動配置だけのノードは移動できない。まずエディターで位置を保存する。座標と移動量は有限で絶対値が 2⁵³−1 以下。履歴はセッション内で最大 64 操作かつ圧縮せず空白を省いた JSON で合計 32 MiB まで。上限を超えると古い履歴から破棄する。

With both read and edit grants, call `onm_positions` with the current revision. Only explicitly saved coordinates of live nodes are returned. Read-only inspection excludes layout, acquisition plans and constant values. Preview and apply the batch above to move voltage by (+15, −12). Use `onm_undo` with revision 1 to restore the previous in-memory document at revision 2. This does not restore permission to run or change a saved copy. Empty history leaves the revision unchanged. History is local to the session and retains up to 64 batches and 32 MiB of compact JSON, dropping the oldest first.

## 信頼境界と制限

- ONM-015～019 のローカル実装。信頼したホストが起動し、専用の標準入出力を保持することをアクセスの前提とする。利用者の本人認証、リモート接続、OS サンドボックスは未実装。ホスト自体のファイルアクセス権は制限しない。
- 起動引数で対象を1ファイルに固定する。ツールにパスを渡すことはできない。入力ファイル、保存データ、通信の1行は各 8 MiB まで。返答にはテキストと構造化結果の両方が入るため上限より小さいグラフでも応答上限に達することがある。
- 読取で公開する ID やラベル、実行結果にも機密情報が入り得る。保存は読取の有無にかかわらず定数や配置を含む全内容を書き出す。外部 AI への送信範囲はホスト側で確認する。保存先は新規作成に限定し、既存ファイルは上書きしない。書込み途中の障害では不完全な新規ファイルが残り得る。
- `--ttl-seconds` は起動ごとに 1～3600 秒、既定 300 秒。ホストの再起動で許可も再発行され、ファイルも読み直す。継続的に許可を取り消すにはホストの設定を外しプロセスを止める。編集内容は保存前に終了すると失われる。
- 実行は組み込みの純粋な演算に限定し、エンジンの予算制限を適用。期限と取消は実行中のノード境界、変更確定前、保存開始前で確認する。通信の取消では確定済みの変更や開始済みの書込みは戻らない。確定済みの編集には onm_undo を使う。処理したツール名、版、結果コードを標準エラーに記録する。永続化はホスト側で行う。
- 外部コード実行、実機操作、変換ツール、外部ツールのグラフ内実行は未提供。ONM-020 の実機停止試験は機器アダプター導入時の課題。

通信は MCP 2025-11-25 の [初期化](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle)、[stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)、[ツール](https://modelcontextprotocol.io/specification/2025-11-25/server/tools)、[取消](https://modelcontextprotocol.io/specification/2025-11-25/basic/utilities/cancellation) を参照。サーバーはこの版を提示する。

## ビルドと試験

Rust stable と Python 3.11 以降を使用する。Python 環境は [クライアント手順](mcp-client.md) を参照。サーバー単独の使用に Python は不要。

```sh
cargo build --locked --release -p onm-mcp
cargo build --locked -p onm-mcp
cargo test --workspace --locked
python -m pip install -r tools/requirements-mcp.txt
python tools/test_mcp_server.py
python tools/test_mcp_client.py
rustup target add wasm32-wasip1
python editor/build.py
python editor/test_mcp.py
```

サーバーは target/release、HTML は `target/` に生成する。ファイルのパスはビルドの最後に表示される。最後の試験は Playwright と Chromium を使用する。
