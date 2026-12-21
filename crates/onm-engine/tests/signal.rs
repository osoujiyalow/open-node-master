//! Scenario 8 and waveform/complex-number contracts. Reference spectra use
//! analytic inputs or a direct DFT independent of the engine's FFT algorithm.
use onm_core::Diagnostic;
use onm_engine::{
    spectrum::{Complex, fft, ifft},
    waveform::{Epoch, Timestamp, Waveform},
};
use std::f64::consts::TAU;

fn ts(seconds: i64, nanos: u32) -> Timestamp {
    Timestamp { seconds, nanos }
}

fn times<T>(wave: &Waveform<T>) -> Vec<(i64, u32)> {
    wave.absolute_times()
        .unwrap()
        .iter()
        .map(|t| (t.seconds, t.nanos))
        .collect()
}

fn c(re: f64, im: f64) -> Complex<f64> {
    Complex::new(re, im)
}

fn close(actual: &[Complex<f64>], expected: &[Complex<f64>]) {
    assert_eq!(actual.len(), expected.len(), "spectrum length changed");
    for (i, (a, b)) in actual.iter().zip(expected).enumerate() {
        let error = (a.re - b.re).hypot(a.im - b.im);
        assert!(error <= 1e-12, "complex error at index {i} was {error}");
    }
}

#[test]
fn scenario_8_round_trip_requires_a_valid_waveform() {
    let mut calls = 0;
    let run = |dt: f64, calls: &mut u32| -> Result<(), Diagnostic> {
        let wave = Waveform::new(ts(7, 0), dt, vec![0., 1., 0., -1.])?;
        assert_eq!(wave.relative_seconds()?, [0., 0.25, 0.5, 0.75]);
        assert_eq!(
            times(&wave),
            [(7, 0), (7, 250_000_000), (7, 500_000_000), (7, 750_000_000)]
        );
        let samples: Vec<_> = wave.samples().iter().map(|&x| c(x, 0.)).collect();
        *calls += 1;
        let bins = fft(&samples)?;
        close(&bins, &[c(0., 0.), c(0., -2.), c(0., 0.), c(0., 2.)]);
        *calls += 1;
        close(&ifft(&bins)?, &samples);
        Ok(())
    };
    assert!(run(0., &mut calls).is_err());
    assert_eq!(calls, 0);
    run(0.25, &mut calls).unwrap();
    // The valid run alone takes two calls.
    assert_eq!(calls, 2);
}

#[test]
fn generic_samples_and_empty_axes_preserve_positions() {
    let wave = Waveform::new(ts(7, 0), 0.25, vec![4_i32, 5, 6]).unwrap();
    assert_eq!(wave.samples(), &[4, 5, 6]);
    assert_eq!(wave.relative_seconds().unwrap(), [0., 0.25, 0.5]);
    let wave = Waveform::new(ts(10, 0), 0.5, vec![2., 4.]).unwrap();
    assert_eq!(wave.samples()[1], 4.);
    assert_eq!(times(&wave), [(10, 0), (10, 500_000_000)]);
    let empty = Waveform::<f64>::new(ts(-2, 3), 0.5, vec![]).unwrap();
    assert_eq!(empty.start(), ts(-2, 3));
    assert_eq!(empty.dt(), 0.5);
    assert!(empty.relative_seconds().unwrap().is_empty());
    assert!(empty.absolute_times().unwrap().is_empty());
    assert!(empty.samples().is_empty());
    assert!(empty.segments().is_empty());
}

#[test]
fn integer_epoch_handles_nanosecond_carry_and_limits() {
    for epoch in [1_700_000_000, -1, i64::MIN, i64::MAX - 1] {
        let wave = Waveform::new(ts(epoch, 999_999_999), 1e-9, vec![0; 3]).unwrap();
        assert_eq!(
            times(&wave),
            [(epoch, 999_999_999), (epoch + 1, 0), (epoch + 1, 1)]
        );
    }
    let wave = Waveform::new(ts(i64::MAX, 999_999_999), 1e-9, vec![0; 2]).unwrap();
    assert_eq!(wave.relative_seconds().unwrap(), [0., 1e-9]);
    assert!(wave.absolute_times().is_err());
}

#[test]
fn round_each_offset_to_even_before_adding_the_start() {
    // Exact binary fraction. Positions 1 and 3 land at 976562.5 and
    // 2929687.5 ns. The odd initial nanosecond must not flip either tie.
    let dt = 1. / 1024.;
    let wave = Waveform::new(ts(2, 1), dt, vec![0; 5]).unwrap();
    assert_eq!(
        wave.relative_seconds().unwrap(),
        [0., dt, 2. * dt, 3. * dt, 4. * dt]
    );
    assert_eq!(
        times(&wave),
        [
            (2, 1),
            (2, 976_563),
            (2, 1_953_126),
            (2, 2_929_689),
            (2, 3_906_251)
        ]
    );
}

#[test]
fn invalid_spacing_and_unrepresentable_axes_are_errors() {
    for dt in [0., -0., -1., f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(Waveform::<f64>::new(ts(0, 0), dt, vec![]).is_err());
    }
    assert!(Waveform::new(ts(0, 1_000_000_000), 1., vec![0]).is_err());
    let wave = Waveform::new(ts(0, 0), f64::MAX, vec![0; 3]).unwrap();
    assert!(wave.relative_seconds().is_err());
    assert!(wave.absolute_times().is_err());
}

#[test]
fn plot_gaps_do_not_remove_samples_or_bridge_invalid_points() {
    let wave = Waveform::new(ts(10, 0), 0.5, vec![1., f64::NAN, 3.]).unwrap();
    assert_eq!(times(&wave), [(10, 0), (10, 500_000_000), (11, 0)]);
    assert_eq!(wave.segments(), vec![0..1, 2..3]);
    assert!(wave.samples()[1].is_nan());
    let wave = Waveform::new(
        ts(0, 0),
        1.,
        vec![
            f64::NEG_INFINITY,
            1.,
            2.,
            f64::NAN,
            f64::INFINITY,
            3.,
            f64::NAN,
        ],
    )
    .unwrap();
    assert_eq!(wave.segments(), vec![1..3, 5..6]);
}

#[test]
fn complex_components_preserve_precision_nan_and_signed_zero() {
    let value: Complex<f64> = Complex::new(3., -4.);
    assert_eq!((value.re, value.im), (3., -4.));
    let value = c(3., f64::NAN);
    assert_eq!(value.re, 3.);
    assert!(value.im.is_nan());
    let value: Complex<f32> = Complex::new(-0_f32, f32::INFINITY);
    assert_eq!(value.re.to_bits(), (-0_f32).to_bits());
    assert_eq!(value.im, f32::INFINITY);
    assert_eq!(c(0., -0.).im.to_bits(), (-0_f64).to_bits());
}

#[test]
fn forward_sign_inverse_scaling_and_asymmetric_complex_input() {
    let impulse = [c(0., 0.), c(1., 0.), c(0., 0.), c(0., 0.)];
    let spectrum = [c(1., 0.), c(0., -1.), c(-1., 0.), c(0., 1.)];
    close(&fft(&impulse).unwrap(), &spectrum);
    close(&ifft(&spectrum).unwrap(), &impulse);
    close(
        &ifft(&[c(0., 0.), c(0., 2.)]).unwrap(),
        &[c(0., 1.), c(0., -1.)],
    );
}

#[test]
fn arbitrary_lengths_match_the_direct_complex_dft_without_padding() {
    for n in [3, 5, 6, 7, 8, 9, 10, 12, 17, 31] {
        let input: Vec<_> = (0..n)
            .map(|i| c((i % 5) as f64 * 0.25, (i % 3) as f64 - 1.))
            .collect();
        for inverse in [false, true] {
            let sign = if inverse { 1. } else { -1. };
            let divisor = if inverse { n as f64 } else { 1. };
            let expected: Vec<_> = (0..n)
                .map(|k| {
                    let mut sum = c(0., 0.);
                    for (i, x) in input.iter().enumerate() {
                        let angle = sign * TAU * ((i * k) % n) as f64 / n as f64;
                        let (sin, cos) = angle.sin_cos();
                        sum.re += x.re * cos - x.im * sin;
                        sum.im += x.re * sin + x.im * cos;
                    }
                    c(sum.re / divisor, sum.im / divisor)
                })
                .collect();
            let actual = if inverse { ifft(&input) } else { fft(&input) }.unwrap();
            close(&actual, &expected);
        }
    }
}

#[test]
fn transforms_reject_empty_and_nonfinite_components_but_keep_one_point() {
    for transform in [fft, ifft] {
        assert!(transform(&[]).is_err());
        let single = [c(-2.5, 1.25)];
        close(&transform(&single).unwrap(), &single);
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(transform(&[c(bad, 0.)]).is_err());
            assert!(transform(&[c(0., 1.), c(2., bad), c(3., 0.)]).is_err());
        }
    }
}

#[test]
fn legacy_epoch_shift_is_applied_once_before_axis_extraction() {
    let before = Timestamp::from_external(2_082_844_799, 999_999_999, Epoch::Legacy1904).unwrap();
    assert_eq!(
        before.to_external(Epoch::Unix1970).unwrap(),
        (-1, 999_999_999)
    );
    let wave = Waveform::new(before, 1e-9, vec![1., 2.]).unwrap();
    let axis = wave.absolute_times().unwrap();
    assert_eq!(axis[1], ts(0, 0));
    assert_eq!(
        axis[1].to_external(Epoch::Legacy1904).unwrap(),
        (2_082_844_800, 0)
    );
    assert!(Timestamp::from_external(i64::MIN, 0, Epoch::Legacy1904).is_err());
    assert!(ts(i64::MAX, 0).to_external(Epoch::Legacy1904).is_err());
}

#[test]
fn floating_product_close_to_half_ns_and_extreme_constant_spectrum() {
    // This binary64 value is just above a half-nanosecond.
    let wave = Waveform::new(ts(0, 0), 5e-10, vec![1., 2.]).unwrap();
    assert_eq!(times(&wave)[1], (0, 1));
    let max = Complex::new(f64::MAX, 0.);
    let zero = Complex::new(0., 0.);
    assert_eq!(ifft(&[max; 3]).unwrap(), [max, zero, zero]);
}
