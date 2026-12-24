//! PERF-009. Group compatible samples without treating a missing value as zero.
#![forbid(unsafe_code)]

use onm_engine::report::{Profile, TestResult, summarize};

fn profile(run: &str, metric: &str, unit: &str, samples: &[Option<f64>]) -> Profile {
    Profile {
        run_id: run.into(),
        metric: metric.into(),
        unit: unit.into(),
        samples: samples.to_vec(),
    }
}

fn test_result(run: &str, name: &str, passed: bool) -> TestResult {
    TestResult {
        run_id: run.into(),
        name: name.into(),
        passed,
    }
}

#[test]
fn execution_time_counts_only_observed_samples() {
    let input = profile("測定 A", "実行時間", "ms", &[Some(2.), None, Some(4.)]);
    let rows = summarize(&[input], &[]).unwrap();
    assert_eq!(rows.len(), 1);
    let run = &rows[0];
    assert_eq!(run.run_id, "測定 A");
    assert_eq!(run.passed, None);
    assert!(run.tests.is_empty());
    assert_eq!(run.measurements.len(), 1);
    let time = &run.measurements[0];
    assert_eq!(time.metric, "実行時間");
    assert_eq!(time.unit, "ms");
    assert_eq!((time.valid, time.missing, time.mean), (2, 1, Some(3.)));
}

#[test]
fn merge_by_exact_run_metric_unit_and_weight_every_sample_equally() {
    let profiles = [
        profile("b", "time", "s", &[Some(2.)]),
        profile("a", "time", "s", &[Some(3.)]),
        profile("a", "time", "ms", &[Some(10.), None]),
        profile("a", "other", "ms", &[Some(0.)]),
        profile("a", "time", "ms", &[None, Some(1.), Some(1.)]),
    ];
    let tests = [
        test_result("c", "only-test", true),
        test_result("a", "z", true),
        test_result("a", "b", false),
        test_result("b", "b", true),
        test_result("a", "a", true),
    ];
    let rows = summarize(&profiles, &tests).unwrap();
    let ids: Vec<_> = rows.iter().map(|r| r.run_id.as_str()).collect();
    assert_eq!(ids, ["a", "b", "c"]);
    let measurements: Vec<_> = rows[0]
        .measurements
        .iter()
        .map(|m| {
            (
                m.metric.as_str(),
                m.unit.as_str(),
                m.valid,
                m.missing,
                m.mean,
            )
        })
        .collect();
    assert_eq!(
        measurements,
        [
            ("other", "ms", 1, 0, Some(0.)),
            ("time", "ms", 3, 2, Some(4.)),
            ("time", "s", 1, 0, Some(3.)),
        ]
    );
    let checks: Vec<_> = rows[0]
        .tests
        .iter()
        .map(|t| (t.name.as_str(), t.passed))
        .collect();
    assert_eq!(checks, [("a", true), ("b", false), ("z", true)]);
    assert_eq!(rows[0].passed, Some(false));
    assert_eq!(rows[1].measurements.len(), 1);
    assert_eq!(rows[1].measurements[0].mean, Some(2.));
    assert_eq!(rows[1].passed, Some(true));
    assert_eq!(rows[1].tests.len(), 1);
    assert_eq!(rows[1].tests[0].name, "b");
    assert!(rows[2].measurements.is_empty());
    assert_eq!(rows[2].passed, Some(true));
    assert_eq!(rows[2].tests[0].name, "only-test");
    for row in &rows {
        assert!(row.tests.iter().all(|test| test.run_id == row.run_id));
    }
}

#[test]
fn empty_and_all_missing_measurements_have_no_mean_or_implied_test_verdict() {
    assert!(summarize(&[], &[]).unwrap().is_empty());
    let profiles = [
        profile("a", "empty", "V", &[]),
        profile("a", "missing", "V", &[None, None]),
        profile("a", "missing", "V", &[None]),
    ];
    let rows = summarize(&profiles, &[]).unwrap();
    assert_eq!(rows[0].passed, None);
    let counts: Vec<_> = rows[0]
        .measurements
        .iter()
        .map(|m| (m.valid, m.missing, m.mean))
        .collect();
    assert_eq!(counts, [(0, 0, None), (0, 3, None)]);
}

#[test]
fn identical_looking_ids_and_unit_case_are_not_normalized() {
    let profiles = [
        profile("ガ", "電圧", "mV", &[Some(1.)]),
        profile("カ\u{3099}", "電圧", "mV", &[Some(2.)]),
        profile("ガ", "電圧", "MV", &[Some(3.)]),
    ];
    let rows = summarize(&profiles, &[]).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].run_id, "カ\u{3099}");
    assert_eq!(rows[0].measurements[0].mean, Some(2.));
    assert_eq!(rows[1].run_id, "ガ");
    assert_eq!(rows[1].measurements.len(), 2);
    assert_eq!(rows[1].measurements[0].unit, "MV");
    assert_eq!(rows[1].measurements[1].unit, "mV");
}

#[test]
fn a_finite_mean_need_not_have_a_representable_naive_sum() {
    let m = f64::MAX;
    let rows = summarize(
        &[
            profile("a", "high", "V", &[Some(m), None, Some(m)]),
            profile("a", "opposite", "V", &[Some(m), Some(-m)]),
        ],
        &[],
    )
    .unwrap();
    assert_eq!(rows[0].measurements[0].mean, Some(m));
    assert_eq!(rows[0].measurements[1].mean, Some(0.));
}

#[test]
fn malformed_groups_and_duplicate_test_names_are_not_silently_merged() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let input = profile("a", "time", "ms", &[Some(2.), None, Some(bad)]);
        assert!(summarize(&[input], &[]).is_err());
    }
    for blank in ["", " \t", "　"] {
        for bad in [
            profile(blank, "time", "ms", &[]),
            profile("a", blank, "ms", &[]),
            profile("a", "time", blank, &[]),
        ] {
            assert!(summarize(&[bad], &[]).is_err());
        }
        for bad in [
            test_result(blank, "test", true),
            test_result("a", blank, true),
        ] {
            assert!(summarize(&[], &[bad]).is_err());
        }
    }
    for passed in [true, false] {
        let tests = [
            test_result("a", "同じ名前", true),
            test_result("b", "同じ名前", true),
            test_result("a", "同じ名前", passed),
        ];
        assert!(summarize(&[], &tests).is_err());
    }
}

#[test]
fn overflow_then_cancellation_preserves_tiny_residuals() {
    for bits in [3, 5] {
        let tiny = f64::from_bits(bits);
        for first in [1e308, -1e308] {
            let values = [first, first, -first, -first, tiny].map(Some);
            let runs = summarize(&[profile("A", "m", "s", &values)], &[]).unwrap();
            assert_eq!(runs[0].measurements[0].mean, Some(f64::from_bits(1)));
        }
    }
}
