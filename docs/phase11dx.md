# 11DX　端子 ID で引数を接続 / Bind arguments by stable port ID

[SUB-002 ～ 004](requirements/operation-specs.md#sub-002入出力宣言) · [Rust 試験 / Tests](../crates/onm-engine/tests/ports_named.rs)

Rust ホストは declare_ports で定義の ID・版と全公開端子の ID、表示名、方向、型を照合できます。表示名は自由に変更できます。入力 p の表示名を「温度」から「試料温度」に変えても、p に渡した値は同じ入力へ届きます。宣言順は配線に影響しません。

- invoke_named は端子 ID と値の対応表から入力を組み立てます。必須端子の不足は ID をまとめて報告します。既定値はキーがない場合だけ使い、0 と false は接続値として扱います。
- invoke_connected は接続された供給元ごとに成功値または失敗診断を受け取ります。供給元が失敗した場合は呼び出し前にその診断を返します。
- この API では入出力に同じ ID を宣言できません。既存の .onm と位置指定呼び出しは従来どおり、入力をそのまま出力できます。

Rust hosts can validate a complete port declaration against a versioned definition with declare_ports. Bindings follow IDs across label changes and reorderings. Direction and type must match. Use Type::Number for f64.

invoke_named accepts a map of values keyed by input ID. Missing required IDs are reported together. Only omitted keys use defaults, including non-trailing defaults. Zero and false remain connected values. invoke_connected propagates a failed source before entering the body. The named API requires unique IDs across directions. Existing positional calls and saved graphs can still expose an input directly as an output.
