# 11DQ　固定版の動的呼び出し / Checked dynamic invocation

[SUB-008](requirements/operation-specs.md#sub-008動的呼出) · [Rust 試験 / Tests](../crates/onm-sdk/tests/dynamic.rs)

ホストは登録済みの純粋計算パッケージの ID と版を指定し、公開入口だけを実行できます。登録、プロジェクトごとの有効化、今回の実行許可はそれぞれ別です。実行許可は信頼できるホストが決めます。グラフの入力からは取得しません。機器操作は許可されません。

The trusted host pins a registered pure package by ID and version. Registration, enabling that version for a project and consenting to this invocation are separate steps. Only the public entry can run. Never take consent from graph data. No device authority is granted.

```rust
use onm_core::{GraphRef, Kind, Scalar, Type, Value};
use onm_sdk::Signature;
let package = GraphRef { id: "lab.double".into(), version: 2 };
let expected = Signature {
    inputs: vec![Type::Scalar(Kind::I32)],
    outputs: vec![Type::Scalar(Kind::I32)],
};
let args = [Value::Typed(Scalar { dtype: Kind::I32, value: "3".into() })];
let result = registry.invoke("実験 A", &package, &expected, &args, host_consent, 42)?;
```

期待署名には既定値付き入力を含む入力型列と、主出力・追加出力の型列を宣言順に指定します。引数では既定値付きの末尾だけ省略できます。未登録は UNKNOWN_GRAPH、許可不足は DENIED、署名不一致は TYPE で、いずれも起動前に停止します。

Supply all input types including defaulted ports and the primary then additional output types in declaration order. Only trailing defaulted arguments can be omitted. Unknown references, denied calls and signature mismatches fail before dispatch. The SDK now directly depends on the workspace engine. Inspection remains execution-free.
