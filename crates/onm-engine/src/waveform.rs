//! UTC sample timestamps and time axes (TYP-011/018, SIG-001/002, UI-013).
use onm_core::{Diagnostic, Kind, Numeric, Scalar, TimeEpoch, Value};
use std::ops::Range;

const NANOS_PER_SECOND: u32 = 1_000_000_000;
const UNIX_OFFSET_1904: i64 = 2_082_844_800;

/// External timestamp origin, always January 1 at midnight UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Epoch {
    Unix1970,
    Legacy1904,
}

impl From<TimeEpoch> for Epoch {
    fn from(epoch: TimeEpoch) -> Self {
        match epoch {
            TimeEpoch::Unix1970 => Self::Unix1970,
            TimeEpoch::Legacy1904 => Self::Legacy1904,
        }
    }
}

// Graph values always store Unix seconds. Only the explicit input and
// output nodes apply the epoch offset, using the same rules as waveforms.
pub(super) fn timestamp(
    seconds: &Value,
    nanos: &Value,
    epoch: TimeEpoch,
) -> Result<Value, &'static str> {
    if seconds.ty() != Kind::I64.scalar() || nanos.ty() != Kind::U32.scalar() {
        return Err("TYPE");
    }
    let (Numeric::Int(s), Numeric::Int(ns)) = (seconds.numeric()?, nanos.numeric()?) else {
        return Err("TYPE");
    };
    let time = Timestamp::from_external(
        i64::try_from(s).map_err(|_| "TIME_RANGE")?,
        u32::try_from(ns).map_err(|_| "WAVE_CONFIG")?,
        epoch.into(),
    )
    .map_err(|e| e.code)?;
    Ok(Value::Timestamp {
        seconds: time.seconds.to_string(),
        nanos: time.nanos,
    })
}

pub(super) fn split_timestamp(
    input: &Value,
    epoch: TimeEpoch,
) -> Result<(Value, Value), &'static str> {
    let Value::Timestamp { seconds, nanos } = input else {
        return Err("TYPE");
    };
    input.check_typed()?;
    let time = Timestamp {
        seconds: seconds.parse().map_err(|_| "TIME_RANGE")?,
        nanos: *nanos,
    };
    let (s, ns) = time.to_external(epoch.into()).map_err(|e| e.code)?;
    Ok((
        Value::Typed(Scalar {
            dtype: Kind::I64,
            value: s.to_string(),
        }),
        Value::Typed(Scalar {
            dtype: Kind::U32,
            value: ns.to_string(),
        }),
    ))
}

/// Unix time in whole seconds rounded down and a nonnegative remainder.
/// For example, half a second before 1970 is (-1, 500_000_000).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp {
    pub seconds: i64,
    pub nanos: u32,
}

impl Timestamp {
    pub fn new(seconds: i64, nanos: u32) -> Result<Self, Diagnostic> {
        if nanos >= NANOS_PER_SECOND {
            return Err(Diagnostic::new("WAVE_CONFIG", "start.nanos"));
        }
        Ok(Self { seconds, nanos })
    }

    pub fn from_external(seconds: i64, nanos: u32, epoch: Epoch) -> Result<Self, Diagnostic> {
        let seconds = match epoch {
            Epoch::Unix1970 => seconds,
            Epoch::Legacy1904 => seconds
                .checked_sub(UNIX_OFFSET_1904)
                .ok_or_else(|| Diagnostic::new("TIME_RANGE", "epoch"))?,
        };
        Self::new(seconds, nanos)
    }

    pub fn to_external(self, epoch: Epoch) -> Result<(i64, u32), Diagnostic> {
        Self::new(self.seconds, self.nanos)?;
        let seconds = match epoch {
            Epoch::Unix1970 => self.seconds,
            Epoch::Legacy1904 => self
                .seconds
                .checked_add(UNIX_OFFSET_1904)
                .ok_or_else(|| Diagnostic::new("TIME_RANGE", "epoch"))?,
        };
        Ok((seconds, self.nanos))
    }

    // Input is a finite, nonnegative offset. Split the whole seconds before
    // scaling so large offsets don't lose low bits to a large nanosecond count.
    fn shifted(self, offset: f64) -> Option<Self> {
        if offset >= 2_f64.powi(64) {
            return None;
        }
        // Resolve apparent half-way products before rounding to integer nanos.
        let fraction = offset.fract();
        let scale = f64::from(NANOS_PER_SECOND);
        let product = fraction * scale;
        let fractional_ns = if product.fract() == 0.5 {
            let residual = fraction.mul_add(scale, -product);
            if residual > 0.0 {
                product.ceil()
            } else if residual < 0.0 {
                product.floor()
            } else {
                product.round_ties_even()
            }
        } else {
            product.round_ties_even()
        };
        let nanos = self.nanos + fractional_ns as u32;
        // An offset spanning two valid instants can exceed i64::MAX seconds.
        let seconds =
            i128::from(self.seconds) + offset as i128 + i128::from(nanos / NANOS_PER_SECOND);
        Some(Self {
            seconds: i64::try_from(seconds).ok()?,
            nanos: nanos % NANOS_PER_SECOND,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Waveform<T> {
    start: Timestamp,
    dt: f64,
    samples: Vec<T>,
}

impl<T> Waveform<T> {
    pub fn new(start: Timestamp, dt: f64, samples: Vec<T>) -> Result<Self, Diagnostic> {
        Timestamp::new(start.seconds, start.nanos)?;
        if !dt.is_finite() || dt <= 0.0 {
            return Err(Diagnostic::new("WAVE_CONFIG", "dt"));
        }
        Ok(Self { start, dt, samples })
    }

    pub fn start(&self) -> Timestamp {
        self.start
    }

    pub fn dt(&self) -> f64 {
        self.dt
    }

    pub fn samples(&self) -> &[T] {
        &self.samples
    }

    fn axis<U>(&self, convert: impl Fn(f64) -> Option<U>) -> Result<Vec<U>, Diagnostic> {
        let mut values = Vec::new();
        values
            .try_reserve_exact(self.samples.len())
            .map_err(|_| Diagnostic::new("LIMIT", "waveform"))?;
        for index in 0..self.samples.len() {
            let offset = index as f64 * self.dt;
            let value = offset
                .is_finite()
                .then_some(offset)
                .and_then(&convert)
                .ok_or_else(|| Diagnostic::new("TIME_RANGE", &format!("sample={index}")))?;
            values.push(value);
        }
        Ok(values)
    }

    pub fn relative_seconds(&self) -> Result<Vec<f64>, Diagnostic> {
        self.axis(Some)
    }

    /// Round each offset independently, never the start or the running sum.
    pub fn absolute_times(&self) -> Result<Vec<Timestamp>, Diagnostic> {
        self.axis(|offset| self.start.shifted(offset))
    }
}

impl Waveform<f64> {
    /// Contiguous finite ranges in the original index space. A singleton
    /// represents one isolated point. Never bridge a NaN or infinity.
    pub fn segments(&self) -> Vec<Range<usize>> {
        let mut ranges = Vec::new();
        let mut start = 0;
        for (index, value) in self.samples.iter().enumerate() {
            if !value.is_finite() {
                if start < index {
                    ranges.push(start..index);
                }
                start = index + 1;
            }
        }
        if start < self.samples.len() {
            ranges.push(start..self.samples.len());
        }
        ranges
    }
}

#[cfg(test)]
mod graph_tests {
    use super::*;
    use TimeEpoch::{Legacy1904, Unix1970};

    #[test]
    fn negative_unix_fraction_round_trips_through_1904_without_borrowing_twice() {
        let scalar = |dtype, text: &str| {
            Value::Typed(Scalar {
                dtype,
                value: text.into(),
            })
        };
        let seconds = scalar(Kind::I64, "2082844799");
        let nanos = scalar(Kind::U32, "500000000");
        let instant = timestamp(&seconds, &nanos, Legacy1904).unwrap();
        assert_eq!(
            instant,
            Value::Timestamp {
                seconds: "-1".into(),
                nanos: 500_000_000
            }
        );
        assert_eq!(
            split_timestamp(&instant, Unix1970),
            Ok((scalar(Kind::I64, "-1"), nanos.clone()))
        );
        assert_eq!(split_timestamp(&instant, Legacy1904), Ok((seconds, nanos)));
    }

    #[test]
    fn conversion_errors_are_retained_at_graph_boundary() {
        let min = Value::Typed(Scalar {
            dtype: Kind::I64,
            value: i64::MIN.to_string(),
        });
        let nanos = |ns: u32| {
            Value::Typed(Scalar {
                dtype: Kind::U32,
                value: ns.to_string(),
            })
        };
        assert_eq!(timestamp(&min, &nanos(0), Legacy1904), Err("TIME_RANGE"));
        assert_eq!(
            timestamp(&min, &nanos(1_000_000_000), Unix1970),
            Err("WAVE_CONFIG")
        );
        let max = Value::Timestamp {
            seconds: i64::MAX.to_string(),
            nanos: 999_999_999,
        };
        assert_eq!(split_timestamp(&max, Legacy1904), Err("TIME_RANGE"));
    }
}
