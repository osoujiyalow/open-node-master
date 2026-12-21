# 11I　模擬操作の権限検査 / Authorization for simulated operations

[受入シナリオ 9・10](requirements/scenarios.md) のうち機器操作の境界を、接続や送信を数える模擬アダプターで検証する。

```sh
cargo test --locked -p onm-sdk --test authorization
```

| 実行許可 / Run | 機器許可 / Device | 接続回数 / Connect | 送信回数 / Send |
|---|---|---:|---:|
| 無 / No | 無 / No | 0 | 0 |
| 有 / Yes | 無 / No | 0 | 0 |
| 無 / No | 有 / Yes | 0 | 0 |
| 有 / Yes | 有 / Yes | 1 | 1 |

対象はカメラ取得、計測器照会、収録開始。表はローカル操作で、それ以外の条件が一致する場合の結果。出力には出力用の許可が必要。外部接続先を指定した場合は、その接続先への明示許可も確認する。

信頼済みのホストが主体・グラフと版・隔離状態・機器と操作・接続先・単調時計を渡す。各期限に達した時点で許可は失効する。期限に加えて取消も扱う場合は `onm_sdk::authorization::dispatch_checked` を使い、ホストが許可の有効性を返す。接続前、送信前、送信後の成功確定前に検査する。接続を試みた後の失敗時にはローカル停止を一度呼ぶ。送信済みの処理は取り消せないため再送しない。

検証範囲は呼び出し中に完結する模擬操作。旧 SDK の直接呼び出し、隔離環境そのものの構築、終了後の監視、実機の停止保証は含まない。MCP には機器操作を公開していない。

## English

Run the test above to exercise camera acquisition, instrument queries and acquisition start without hardware. The table assumes matching local scopes. Output needs its own action grant. An external endpoint also needs a matching connection grant.

The trusted host supplies the principal, pinned graph revision, isolation status, device, action, endpoint and monotonic clock. Deadlines are exclusive. Use `dispatch_checked` for revocable grants. It checks before connection, before sending and before reporting success. Failure after a connection attempt invokes local stop once. It never retries a send.

Only synchronous simulated calls are covered. The module does not create a sandbox, change legacy direct SDK methods, monitor asynchronous work or guarantee physical stops. MCP exposes no device operation.
