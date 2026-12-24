//! PERF-008: compare paired samples with reference-relative, inclusive tolerances.
#![forbid(unsafe_code)]

use onm_core::regression::compare;
use serde_json::{Value, json};

fn report(reference: &[f64], measured: &[f64], absolute: f64, relative: f64) -> Value {
    let result = compare(reference, measured, absolute, relative).unwrap();
    assert_eq!(result.passed, result.differences.is_empty());
    for d in &result.differences {
        assert!(d.reference.is_none_or(f64::is_finite));
        assert!(d.measured.is_none_or(f64::is_finite));
    }
    serde_json::to_value(result).unwrap()
}

#[test]
fn requirement_examples_include_the_boundary_and_report_only_failures() {
    let result = report(
        &[100., 100., 0., 0., -100., -100., 0.],
        &[102., 103., 1., -1., -102., -103., 1.25],
        1.0,
        0.01,
    );
    assert_eq!(
        result,
        json!({
            "passed": false, "differences": [
                {"index":1, "reason":"tolerance","reference":100.0,"measured":103.0},
                {"index":5, "reason":"tolerance","reference":-100.0,"measured":-103.0},
                {"index":6, "reason":"tolerance","reference":0.0,"measured":1.25}
            ]
        })
    );
}

#[test]
fn reference_magnitude_alone_sets_the_relative_allowance() {
    // 6 exceeds 0.5 * 10, but not 0.5 * 16. A symmetric max would pass both.
    assert!(!compare(&[10.], &[16.], 0., 0.5).unwrap().passed);
    assert!(compare(&[16.], &[10.], 0., 0.5).unwrap().passed);
    let just_over = f64::from_bits(1.0_f64.to_bits() + 1);
    assert!(!compare(&[0.], &[just_over], 1., f64::MAX).unwrap().passed);
    let tiny = f64::from_bits(1);
    assert!(!compare(&[0.], &[tiny], 0., 0.).unwrap().passed);
    assert!(compare(&[0.], &[tiny], tiny, 0.).unwrap().passed);
}

#[test]
fn equal_empty_or_signed_zero_inputs_have_no_differences() {
    for values in [vec![], vec![0., -0., f64::MAX, -f64::MAX]] {
        assert_eq!(
            report(&values, &values, 0., 0.),
            json!({"passed":true, "differences":[]})
        );
    }
    assert!(compare(&[-0.], &[0.], -0., -0.).unwrap().passed);
}

#[test]
fn unequal_lengths_preserve_every_unmatched_sample_and_prior_mismatch() {
    assert_eq!(
        report(&[2., 3., 4.], &[5.], 0., 0.)["differences"],
        json!([
            {"index":0, "reason":"tolerance","reference":2.0,"measured":5.0},
            {"index":1, "reason":"missing_measurement","reference":3.0,"measured":null},
            {"index":2, "reason":"missing_measurement","reference":4.0,"measured":null}
        ])
    );
    assert_eq!(
        report(&[], &[0., -3.], f64::MAX, f64::MAX)["differences"],
        json!([
            {"index":0, "reason":"missing_reference","reference":null,"measured":0.0},
            {"index":1, "reason":"missing_reference","reference":null,"measured":-3.0}
        ])
    );
}

#[test]
fn non_finite_pairs_never_pass_or_put_non_finite_numbers_in_the_report() {
    let result = report(
        &[f64::NAN, 2., f64::INFINITY, f64::NEG_INFINITY, 7.],
        &[1., f64::NEG_INFINITY, f64::INFINITY, f64::NAN, 7.],
        f64::MAX,
        f64::MAX,
    );
    assert_eq!(
        result["differences"],
        json!([
            {"index":0, "reason":"non_finite","reference":null,"measured":1.0},
            {"index":1, "reason":"non_finite","reference":2.0,"measured":null},
            {"index":2, "reason":"non_finite","reference":null,"measured":null},
            {"index":3, "reason":"non_finite","reference":null,"measured":null}
        ])
    );
}

#[test]
fn malformed_allowances_are_errors_even_with_no_samples() {
    for x in [
        -f64::from_bits(1),
        -1.,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        for (absolute, relative) in [(x, 0.), (0., x)] {
            assert!(compare(&[], &[], absolute, relative).is_err());
            assert!(compare(&[1.], &[1.], absolute, relative).is_err());
        }
    }
}

#[test]
fn an_overflowing_difference_is_not_automatically_inside_an_overflowing_limit() {
    let m = f64::MAX;
    // Mathematical distance = 2*m. Both 1.5*m and 2*m overflow binary64.
    for (absolute, relative, expected) in [
        (m, 0., false),
        (m, 0.5, false),
        (0., 1.5, false),
        (m, 1., true),
        (0., 2., true),
        (0., m, true),
    ] {
        let result = compare(&[m, -m], &[-m, m], absolute, relative).unwrap();
        assert_eq!(
            result.passed, expected,
            "absolute={absolute}, relative={relative}"
        );
        assert_eq!(result.differences.len(), if expected { 0 } else { 2 });
    }
}

#[test]
fn tiny_differences_do_not_collapse_at_the_boundary() {
    assert!(!compare(&[1e300], &[-1.], 0., 1.).unwrap().passed);
    assert!(compare(&[1e300], &[-1.], 1., 1.).unwrap().passed);
    let tiny = f64::from_bits(1);
    assert!(!compare(&[tiny], &[0.], 0., 0.75).unwrap().passed);
    assert!(compare(&[tiny], &[0.], 0., 1.).unwrap().passed);
    assert!(!compare(&[1.], &[-1e-30], 1., 0.).unwrap().passed);
}
