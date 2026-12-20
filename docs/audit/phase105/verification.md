# フェーズ10.5　試験記録

Linux x86_64、Rust 1.100.1、Python 3.12.14、Chromium 156.0.8078.79。機器は模擬環境。Windows・実IME・LabVIEW本体・物理機器は未試験。

## 基本検査

| 実行内容 | 結果 |
|---|---|
| cargo fmt --all -- --check | 合格 |
| cargo clippy --workspace --all-targets --locked -- -D warnings | 合格 |
| cargo build --workspace --locked | 成功 |
| cargo test --workspace --locked | 168件合格 |
| python3 editor/build.py | HTML再生成成功 |
| python3 docs/requirements/check.py | 31分野・454 ID・454仕様 |
| python3 schemas/test_schema.py | 6件合格 |
| python3 tools/test_convert.py | 4件合格 |
| python3 tools/test_convert75.py | 13件合格 |
| python3 tools/test_mcp_client.py | 6件合格 |
| python3 tools/test_mcp_server.py | OK: MCP grants, redaction, preview, atomic edits, conflicts, revision pinning, save, expiry |
| python3 tools/test_sdk.py | 13件合格 |
| python3 tools/test_tdms.py | 6件合格 |

## Chromium で実行した12本

すべて終了コード0。下表は各スクリプトの最終出力。

| editor 内のファイル | 結果 |
|---|---|
| test_browser.py | OK: bilingual IME simulation, UTF-8 roundtrip, subgraph, all examples, drag, wire, diagnostics |
| test_workbench.py | OK: panel inputs, array validation, waveform, save, undo and menus |
| test_projects.py | OK: tree search, external definitions, conflict, migration, recovery, quota |
| test_debug.py | OK: live pause, probes, step into/over/out, conditional loop stops, metrics and cancellation |
| test_mcp.py | OK: offline MCP config, Japanese/English, paths, grants, TTL, clipboard |
| test_live.py | OK: DAQ check, live frames, cancel, rerun, synchronous CSV, deadline suppression and persistence |
| test_frames.py | OK: For history, nested While, Sequence output, Case IME simulation |
| test_plugins.py | OK: offline package export, permissions, registration, embedded snapshot, save/reopen |
| test_bridge.py | OK: preview, Japanese import, time and value arrays, CSV export, migration inventory, EN |
| test_daq.py | OK: offline DAQ, timeout, invalid rate, array insertion, execution, undo and retrigger |
| test_convert.py | OK: offline Python/Rust import, export, files, rejection, dirty guard, no graph run |
| test_convert75.py | OK: 28 bilingual examples imported and exported without execution |

## 追加点検

CLI の条件と結果は probes.py と observed.json、エディターは editor_probes.py と editor-observed.json を参照。これらは観測用であり、上記の合格件数には含めていない。

台帳の CSV・JSON で全454件の ID と判定を突合。オフラインの Chromium で HTML の検索、分野・優先度・判定の絞り込み、個別仕様の表示、幅390と1280ピクセルでの表示範囲を確認した。
