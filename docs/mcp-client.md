# ONM のローカル MCP クライアント

ONM-016 の試作 CLI は、許可された外部ツールの候補を JSON で列挙します。指定した場合だけ、1 セッションで 1 件を呼び出します。エディターのグラフ登録、外部 AI への送信、リモート接続、機器制御の許可管理は対象外です。

## 準備

Python 3.11 以上を使います。リポジトリ直下で、以下の例では仮想環境を作成します。

```sh
python -m venv .venv
.venv/bin/python -m pip install -r tools/requirements-mcp.txt
.venv/bin/python tools/test_mcp_client.py
cargo build --locked -p onm-mcp
```

Windows では Python のパスを `.venv\Scripts\python.exe`、サーバー名を `onm-mcp.exe` に読み替えてください。テストにはローカルの模擬プロセスを使用します。

## 接続許可と操作許可

次の例は POSIX シェル用です。自分でビルドした実行ファイルと、渡すファイルおよび引数を確認してから実行してください。

```sh
client() {
  .venv/bin/python tools/mcp_client.py \
    --server "$PWD/target/debug/onm-mcp" \
    --server-arg=--project --server-arg="$PWD/examples/temperature.onm" \
    --server-arg=--read --connect --allow onm_validate "$@"
}
client
client --call onm_validate --grant onm_validate --input '{}'
```

- `--server` はローカル実行ファイルの絶対パスです。`--server-arg` は 1 引数ずつ指定します。`--connect` はこの起動に限る接続許可で、省略時は子プロセスを起動しません。
- `--read` は ONM サーバー側で与える読み取り権限です。クライアントは `--allow` で完全一致した名前だけを候補に残します。複数指定できます。最初の例は候補一覧を返し、呼び出しません。
- 2 番目は `--call` と `--grant` と候補名が一致した場合にだけ入力を検査し、1 回呼び出します。結果は `name` と検証済みの `result` です。編集や実行を許可するにはサーバー側の権限も別途必要です。プロセス終了時にサーバーのメモリー上の変更は失われます。
- `--timeout` は起動・列挙・呼び出しを合わせた待機期限で、既定 10 秒、最大 120 秒です。プロセス終了処理には別途時間がかかります。失敗は標準エラーに JSON を出力し、終了コードを非ゼロにします。失敗した呼び出しを自動再試行しません。

## 検証の範囲

[公式 Python SDK](https://github.com/modelcontextprotocol/python-sdk) を使い、[MCP のツール仕様](https://modelcontextprotocol.io/specification/2025-11-25/server/tools) のうち、入力・出力ともにオブジェクト型のスキーマを提示するツールを扱います。JSON Schema Draft 2020-12 の型、必須項目、列挙、数値・長さの制約、配列、oneOf・anyOf 等の限定した構文を許可します。外部参照、正規表現、未対応キーワード、重複した候補名、構造化結果の欠落、エラー結果は拒否します。自由記述の応答は実行・表示せず、リンクの取得も行いません。

スキーマは各 64 KiB、入力と構造化結果は各 1 MiB までです。サイズは ASCII エスケープした JSON で判定します。これは SDK がデコードした後の検査です。受信バイト数や子プロセスの資源消費を制限するサンドボックスではありません。

**列挙だけでもサーバーのプログラムが実行されます。** 信頼できる実行ファイルと引数だけを指定し、受け取った説明やスキーマを指示として使わないでください。入力 JSON やサーバー引数はプロセス一覧・シェル履歴に残り得るため、秘密情報を含めないでください。型の一致は内容や副作用の安全性を保証しません。機器につながるサーバーはこの試作では使用しないでください。
