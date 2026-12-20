use onm_core::{Diagnostic, Node, Op, Value};

const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

/// Evaluate one node from its ordered data inputs, without performing any I/O.
pub(crate) fn eval(node: &Node, inputs: &[&Value]) -> Result<Value, Diagnostic> {
    use Value::{Bool, Number, Text};

    let error = |code| Diagnostic::new(code, &node.id);
    let arity = match &node.op {
        Op::Constant(_) => 0,
        Op::Length | Op::ByteLength | Op::Case { .. } | Op::Display => 1,
        Op::Add | Op::Multiply | Op::Divide | Op::Greater | Op::Concat => 2,
    };
    if inputs.len() != arity {
        return Err(error("ARITY"));
    }

    let check = |value: &Value| match value {
        Number(n) if !n.is_finite() => Err(error("NON_FINITE")),
        Text(s) if s.len() > MAX_TEXT_BYTES => Err(error("LIMIT")),
        _ => Ok(()),
    };
    for input in inputs {
        check(input)?;
    }

    let value = match (&node.op, inputs) {
        (Op::Constant(value), []) => value,
        (Op::Display, [value]) => *value,
        (Op::Case { arms, default }, [Text(key)]) => arms.get(key).unwrap_or(default),
        (Op::Length, [Text(s)]) => return Ok(Number(s.chars().count() as f64)),
        (Op::ByteLength, [Text(s)]) => return Ok(Number(s.len() as f64)),
        (Op::Concat, [Text(a), Text(b)]) => {
            // Reject oversized results before allocating a combined buffer.
            if a.len() + b.len() > MAX_TEXT_BYTES {
                return Err(error("LIMIT"));
            }
            let mut result = String::with_capacity(a.len() + b.len());
            result.push_str(a);
            result.push_str(b);
            return Ok(Text(result));
        }
        (Op::Greater, [Number(a), Number(b)]) => return Ok(Bool(a > b)),
        (Op::Divide, [Number(_), Number(b)]) if *b == 0.0 => return Err(error("DIV_ZERO")),
        (Op::Add, [Number(a), Number(b)]) => &Number(a + b),
        (Op::Multiply, [Number(a), Number(b)]) => &Number(a * b),
        (Op::Divide, [Number(a), Number(b)]) => &Number(a / b),
        _ => return Err(error("TYPE")),
    };
    check(value)?;
    Ok(value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Value::{Bool, Number, Text};

    fn run(op: Op, inputs: &[&Value]) -> Result<Value, Diagnostic> {
        let node = Node {
            id: "op".into(),
            label: String::new(),
            op,
            inputs: vec![],
            after: vec![],
        };
        eval(&node, inputs)
    }

    fn failure(code: &'static str) -> Result<Value, Diagnostic> {
        Err(Diagnostic::new(code, "op"))
    }

    #[test]
    fn arithmetic_uses_ordered_operands() {
        let args = [&Number(7.0), &Number(2.0)];
        assert_eq!(run(Op::Add, &args), Ok(Number(9.0)));
        assert_eq!(run(Op::Multiply, &args), Ok(Number(14.0)));
        assert_eq!(run(Op::Divide, &args), Ok(Number(3.5)));
        assert_eq!(run(Op::Greater, &args), Ok(Bool(true)));
        assert_eq!(run(Op::Greater, &[args[0], args[0]]), Ok(Bool(false)));
    }

    #[test]
    fn rejects_non_finite_values_and_both_zero_signs() {
        for zero in [0.0, -0.0] {
            assert_eq!(
                run(Op::Divide, &[&Number(1.0), &Number(zero)]),
                failure("DIV_ZERO")
            );
        }
        let max = Number(f64::MAX);
        assert_eq!(run(Op::Add, &[&max, &max]), failure("NON_FINITE"));
        assert_eq!(run(Op::Multiply, &[&max, &max]), failure("NON_FINITE"));
        assert_eq!(
            run(Op::Divide, &[&max, &Number(0.5)]),
            failure("NON_FINITE")
        );
        assert_eq!(
            run(Op::Greater, &[&Number(f64::NAN), &max]),
            failure("NON_FINITE")
        );
        assert_eq!(
            run(Op::Constant(Number(f64::INFINITY)), &[]),
            failure("NON_FINITE")
        );
    }

    #[test]
    fn unicode_lengths_count_scalars_or_utf8_bytes() {
        let a = Text("e\u{301}".into());
        let b = Text("😀".into());
        let joined = run(Op::Concat, &[&a, &b]).unwrap();
        assert_eq!(joined, Text("e\u{301}😀".into()));
        assert_eq!(run(Op::Length, &[&joined]), Ok(Number(3.0)));
        assert_eq!(run(Op::ByteLength, &[&joined]), Ok(Number(7.0)));
        assert_eq!(run(Op::Length, &[&Text(String::new())]), Ok(Number(0.0)));
    }

    #[test]
    fn limits_utf8_bytes_including_concatenated_results() {
        let at_limit = Text("a".repeat(MAX_TEXT_BYTES));
        assert_eq!(
            run(Op::ByteLength, &[&at_limit]),
            Ok(Number(MAX_TEXT_BYTES as f64))
        );
        assert_eq!(
            run(Op::Concat, &[&at_limit, &Text("b".into())]),
            failure("LIMIT")
        );
        assert_eq!(
            run(Op::Constant(Text("a".repeat(MAX_TEXT_BYTES + 1))), &[]),
            failure("LIMIT")
        );
    }

    #[test]
    fn case_uses_exact_keys_and_default() {
        let case = Op::Case {
            arms: [("é".into(), Bool(true))].into(),
            default: Bool(false),
        };
        assert_eq!(run(case.clone(), &[&Text("é".into())]), Ok(Bool(true)));
        assert_eq!(run(case, &[&Text("e\u{301}".into())]), Ok(Bool(false)));
    }

    #[test]
    fn constants_and_display_preserve_types() {
        for v in [Number(-2.5), Text("値".into()), Bool(false)] {
            let output = run(Op::Constant(v.clone()), &[]).unwrap();
            assert_eq!(run(Op::Display, &[&output]), Ok(v));
        }
    }

    #[test]
    fn malformed_inputs_have_node_specific_diagnostics() {
        assert_eq!(run(Op::Display, &[]), failure("ARITY"));
        assert_eq!(
            run(Op::Constant(Bool(true)), &[&Bool(false)]),
            failure("ARITY")
        );
        assert_eq!(run(Op::Add, &[&Number(1.0)]), failure("ARITY"));
        assert_eq!(run(Op::Length, &[&Bool(true)]), failure("TYPE"));
        assert_eq!(
            run(Op::Divide, &[&Bool(true), &Number(0.0)]),
            failure("TYPE")
        );
        assert_eq!(
            run(Op::Concat, &[&Text("a".into()), &Number(1.0)]),
            failure("TYPE")
        );
    }
}
