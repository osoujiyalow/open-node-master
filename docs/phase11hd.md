# 11HD　枠内の演算で入力の型を確認する / Check arithmetic inputs in place

ループ・分岐・順次領域で内部の配線を表示し、「検証」を押します。加算・減算・乗算で入力に問題が見つかると、Rust の検査が特定した線に赤い破線が重なります。ポインターを合わせると元の型、入力番号、理由を読めます。

- `TYPE`　数値が必要な位置に「温度」という文字列をつなぐと、その線を示します。
- `PROMOTION`　両方を表せる共通の数値型がない場合、該当する両入力を示します。例えば符号付き64ビット整数と符号なし64ビット整数の組合せです。

実行順の線や、同じ ID を持つ別の版の配線は強調しません。編集後は再検証してください。ここで強調するのは検査が対象の入力番号を返した箇所です。ほかの診断は検証結果の欄を確認してください。

## English

Expand a loop, branch or sequence step and choose **Check**. For addition, subtraction and multiplication, red dashes identify the exact inputs reported by the Rust validator. Hover to read the original type and the reason. A nonnumeric operand produces `TYPE`. Incompatible numeric types such as i64 and u64 produce `PROMOTION`. Check again after edits.

[ED-007](requirements/operation-specs.md) · [日英の試験 / Regression test](../editor/test_inner_issues.py)
