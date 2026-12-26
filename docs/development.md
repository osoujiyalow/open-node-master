# 開発環境・Git運用

## GitHub / Codespaces

公開リポジトリをソースの正本とする。PCごとにcloneし、pull/pushで変更を共有する。Google Drive等で.gitや作業ツリーを直接同期しない。CodespacesはLinuxコンテナを利用し、実機はつながらないため、Windows等で機器テストを行う。

1. GitHubのCode → Codespacesで開発環境を作成する。
2. .devcontainer/devcontainer.json が設定された開発環境で作業を開始する。
3. cargo test --workspace --locked で最小構成を確認する。
4. 作業をコミットし、pushする。Codespacesは利用終了時に停止して課金枠を管理する。

Codex CloudなどのAIでは、リポジトリを選択し、AGENTS.mdを確認させる。各タスクは独立した作業環境なので、作業ブランチとPRで同期する。クラウド環境のネットワーク・Rustツールチェーンを初回確認する。

## ローカル開発

Rustをrustupでインストールする。rust-toolchain.tomlはstableを選択し、rustfmt・clippyを指定する。現段階では固定バージョンを採用せず、初回CI結果を基に必要なら固定する。

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p onm-cli -- --version
```

## ブラウザー版の確認

[ビルドと試験の手順](phase11ha.md)に従って HTML を生成し、基本試験と変更範囲の試験を実行する。新しいブラウザー試験でエディターを開くときは、[共通の出力先](../editor/bundle_path.py)を使う。

## Git運用
- mainを安定した基準にし、今後はfeature/*やfix/*で小さく作業してPRで統合する。
- コミット前にdiff・テスト・秘密情報混入を確認する。
- 自動テストはLinux/Windows/macOSで実施する。iOS/Android、GUI、機器ドライバは別途追加を検討する。
- 個人のメールアドレス、大学/研究室の非公開資料、APIキー、機器の資格情報は公開しない。

Sources: [Codespaces](https://docs.github.com/en/codespaces/about-codespaces/what-are-codespaces), [Rust CI](https://docs.github.com/en/actions/tutorials/build-and-test-code/rust), [Codex Cloud](https://learn.chatgpt.com/docs/cloud).
