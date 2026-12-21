//! NUM-022 and SIG-010/011. The transform length is always the input length.
//! Bluestein's algorithm pads only its internal convolution, never the signal.
use onm_core::Diagnostic;
use std::f64::consts::TAU;

/// Real and imaginary components of the same precision.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex<F = f64> {
    pub re: F,
    pub im: F,
}

impl<F> Complex<F> {
    /// Preserve each component independently, including signed zero and NaN.
    pub const fn new(re: F, im: F) -> Self {
        Self { re, im }
    }
}

impl Complex {
    fn times(self, b: Self) -> Self {
        Self::new(
            self.re * b.re - self.im * b.im,
            self.re * b.im + self.im * b.re,
        )
    }

    fn scaled(self, factor: f64) -> Self {
        Self::new(self.re * factor, self.im * factor)
    }

    fn finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

/// Natural bin order, negative exponential, no normalization or window.
pub fn fft(input: &[Complex]) -> Result<Vec<Complex>, Diagnostic> {
    transform(input, false)
}

/// Positive exponential and 1/N normalization. No conjugate symmetry required.
pub fn ifft(input: &[Complex]) -> Result<Vec<Complex>, Diagnostic> {
    transform(input, true)
}

fn transform(input: &[Complex], inverse: bool) -> Result<Vec<Complex>, Diagnostic> {
    let op = if inverse { "ifft" } else { "fft" };
    let error = |code| Diagnostic::new(code, op);
    let n = input.len();
    if n == 0 {
        return Err(error("FFT_EMPTY"));
    }
    let capacity = crate::BYTE_BUDGET / size_of::<Complex>();
    // Bound n before calculating the convolution length, also on wasm32.
    if n > capacity {
        return Err(error("LIMIT"));
    }
    let radix = n.is_power_of_two();
    let m = if radix {
        n
    } else {
        (2 * n - 1).next_power_of_two()
    };
    if !radix && m > capacity / 2 {
        return Err(error("LIMIT"));
    }
    // Allow for unnormalized butterfly sums and, for convolution, two
    // forward transforms, a pointwise product and an inverse transform.
    // Use a power of two so ordinary inputs keep their full dynamic range.
    let margin = if radix {
        4.0 * n as f64
    } else {
        16.0 * (m as f64).powi(3)
    };
    let threshold = f64::MAX / margin;
    let mut scale = 1.0;
    for &x in input {
        if !x.finite() {
            return Err(error("NON_FINITE"));
        }
        if x.re.abs().max(x.im.abs()) > threshold {
            scale = margin;
        }
    }
    let buffer = |len| {
        let mut data = Vec::new();
        data.try_reserve_exact(len).map_err(|_| error("LIMIT"))?;
        data.resize(len, Complex::default());
        Ok::<_, Diagnostic>(data)
    };
    // The DC pair has an exact solution. A chirp round-off error near
    // f64::MAX could otherwise overflow a representable constant signal.
    if input.iter().all(|&x| x == input[0]) {
        let mut out = buffer(n)?;
        out[0] = if inverse {
            input[0]
        } else {
            input[0].scaled(n as f64)
        };
        return if out[0].finite() {
            Ok(out)
        } else {
            Err(error("NON_FINITE"))
        };
    }
    if input[1..].iter().all(|&x| x == Complex::default()) {
        let mut out = buffer(n)?;
        out.fill(if inverse {
            input[0].scaled(1.0 / n as f64)
        } else {
            input[0]
        });
        return Ok(out);
    }
    let mut data = buffer(m)?;
    for (out, &x) in data.iter_mut().zip(input) {
        *out = x.scaled(1.0 / scale);
    }
    if radix {
        radix_two(&mut data, inverse);
    } else {
        bluestein(&mut data, &mut buffer(m)?, n, inverse);
        data.truncate(n);
        data.shrink_to_fit();
    }
    let factor = if inverse { scale / n as f64 } else { scale };
    for x in &mut data {
        *x = x.scaled(factor);
        if !x.finite() {
            return Err(error("NON_FINITE"));
        }
    }
    Ok(data)
}

// Exact cardinal roots avoid leaking large real values into the imaginary axis.
fn root(k: usize, period: usize, inverse: bool) -> Complex {
    let sign = if inverse { 1.0 } else { -1.0 };
    match 4 * k {
        0 => Complex::new(1.0, 0.0),
        q if q == period => Complex::new(0.0, sign),
        q if q == 2 * period => Complex::new(-1.0, 0.0),
        q if q == 3 * period => Complex::new(0.0, -sign),
        _ => {
            let (sin, cos) = (TAU * k as f64 / period as f64).sin_cos();
            Complex::new(cos, sign * sin)
        }
    }
}

// Iterative decimation in time. Both signs are unnormalized.
fn radix_two(data: &mut [Complex], inverse: bool) {
    let n = data.len();
    let bits = n.ilog2();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            data.swap(i, j);
        }
    }
    for stage in 1..=bits {
        let width = 1 << stage;
        let half = width / 2;
        for j in 0..half {
            let w = root(j, width, inverse);
            for block in data.chunks_exact_mut(width) {
                let a = block[j];
                let b = block[j + half].times(w);
                block[j] = Complex::new(a.re + b.re, a.im + b.im);
                block[j + half] = Complex::new(a.re - b.re, a.im - b.im);
            }
        }
    }
}

fn bluestein(data: &mut [Complex], kernel: &mut [Complex], n: usize, inverse: bool) {
    // 2jk = j² + k² - (j-k)². Reduce the square modulo 2N in integer
    // arithmetic before computing the angle, including on 32-bit targets.
    let chirp = |k: usize| {
        let phase = (k as u64).pow(2) % (2 * n) as u64;
        root(phase as usize, 2 * n, inverse)
    };
    let m = data.len();
    for (k, x) in data[..n].iter_mut().enumerate() {
        let w = chirp(k);
        *x = x.times(w);
        kernel[k] = Complex::new(w.re, -w.im);
        if k > 0 {
            kernel[m - k] = kernel[k];
        }
    }
    radix_two(data, false);
    radix_two(kernel, false);
    for (x, &y) in data.iter_mut().zip(kernel.iter()) {
        *x = x.times(y);
    }
    radix_two(data, true);
    for (k, x) in data[..n].iter_mut().enumerate() {
        *x = x.scaled(1.0 / m as f64).times(chirp(k));
    }
}
