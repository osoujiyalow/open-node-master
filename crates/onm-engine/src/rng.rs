//! Reproducible simulation draws with explicit, versioned state.
use onm_core::{Kind, Numeric, RNG_METHOD, RNG_VERSION, Value, check_rng_state};

/// Return one uniform f64 in [0, 1) and the next SplitMix64 v1 state.
///
/// Accepts a typed u64 seed or the state returned by a previous call.
/// There is no global stream. Identical inputs always produce identical
/// outputs, including across worker threads. For simulation only; do not
/// use this generator for keys, tokens or other security-sensitive values.
pub fn random_uniform(input: &Value) -> Result<(Value, Value), &'static str> {
    let previous = match input {
        Value::Typed(seed) if seed.dtype == Kind::U64 => {
            let Numeric::Int(n) = seed.dtype.parse(&seed.value)? else {
                return Err("TYPE");
            };
            u64::try_from(n).map_err(|_| "NUM_RANGE")?
        }
        Value::RngState {
            method,
            version,
            state,
        } => check_rng_state(method, *version, state)?,
        _ => return Err("TYPE"),
    };

    // Store the incremented counter, never the mixed output word.
    let next = previous.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = next;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;

    // Dropping 11 bits before conversion prevents rounding up to 1.0.
    let sample = (z >> 11) as f64 * (1.0 / (1_u64 << 53) as f64);
    let state = Value::RngState {
        method: RNG_METHOD.to_owned(),
        version: RNG_VERSION,
        state: next.to_string(),
    };
    Ok((Value::Number(sample), state))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_wraps_to_zero_before_mixing() {
        let state = |word: u64| Value::RngState {
            method: RNG_METHOD.to_owned(),
            version: RNG_VERSION,
            state: word.to_string(),
        };
        let previous = state(0x61c8_8646_80b5_83eb);
        assert_eq!(
            random_uniform(&previous),
            Ok((Value::Number(0.0), state(0)))
        );
    }
}
