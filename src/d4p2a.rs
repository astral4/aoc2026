//! Overview:
//! 1. Call a shift `d` bad if two letters `d` apart ever disagree. `p` works exactly when none of p, 2p, 3p, ... below n is bad.
//! 2. Find every bad shift at once. Encode letter k as the unit vector at angle 60°·k and `?` as the zero vector.
//!    For a pair of letters, 1 - cos(angle difference) is 0 when they match and at least 1/2 when they don't, so:
//!
//!      `W(d) = Σ_i L[i]L[i+d] - Σ_i C[i]C[i+d] - Σ_i S[i]S[i+d]`
//!
//!    where L = 1 for a letter; C/S = cosine/sine of its angle, all 0 for `?`. W(d) is zero when shift `d` has no conflict.
//! 3. Scan p = 1, 2, ... for the first one with no bad multiple. This is at most n/1 + n/2 + ... ≈ n ln n lookups.

use anyhow::{Result, bail};
use realfft::RealFftPlanner;
use std::io::{Read, read_to_string};
use std::iter::zip;

const INVALID: u8 = u8::MAX;
const CODE: [u8; 256] = {
    let mut t = [INVALID; 256];
    t[b'r' as usize] = 0;
    t[b'o' as usize] = 1;
    t[b'y' as usize] = 2;
    t[b'g' as usize] = 3;
    t[b'b' as usize] = 4;
    t[b'v' as usize] = 5;
    t[b'?' as usize] = 6;
    t
};

/// Per-code values of L, C and S.
const H: f32 = 0.866_025_4; // sqrt(3)/2
const ONE: [f32; 7] = [1., 1., 1., 1., 1., 1., 0.];
const COS: [f32; 7] = [1., 0.5, -0.5, -1., -0.5, 0.5, 0.];
const SIN: [f32; 7] = [0., H, H, 0., -H, -H, 0.];

pub fn solve(reader: impl Read) -> Result<()> {
    let mut codes = Vec::new();
    for b in read_to_string(reader)?.bytes() {
        if b == b'\n' || b == b'\r' {
            continue;
        }
        let code = CODE[b as usize];
        if code == INVALID {
            bail!("invalid byte")
        }
        codes.push(code);
    }

    let n = codes.len();
    if n == 0 {
        println!("0");
        return Ok(());
    }

    let bad = bad_shifts(&codes, n);
    let answer = (1..=n)
        .find(|&p| (p..n).step_by(p).all(|d| !bad[d]))
        .expect("p = n always works");

    println!("{answer}");
    Ok(())
}

/// `bad[d]` is true when some pair of positions `d` apart holds two different letters.
fn bad_shifts(codes: &[u8], len: usize) -> Vec<bool> {
    // Any length >= 2 * len - 1 keeps the circular correlation from wrapping around.
    // FFT lengths with large prime factors are much slower, so we use the smallest 2^k or 3 * 2^k that works.
    let min_len = 2 * len - 1;
    let pow2 = min_len.next_power_of_two();
    let fft_len = if pow2 / 4 * 3 >= min_len {
        pow2 / 4 * 3
    } else {
        pow2
    };
    let fft = RealFftPlanner::<f32>::new().plan_fft_forward(fft_len);
    let mut scratch = fft.make_scratch_vec();
    let mut buf = fft.make_input_vec();
    let mut spec = fft.make_output_vec(); // fft_len/2 + 1 >= len entries
    let mut power = vec![0.; spec.len()];

    // The transform of an autocorrelation is the squared magnitude of the array's transform,
    // so we accumulate |F(L)|^2 - |F(C)|^2 - |F(S)|^2.
    for (values, sign) in [(&ONE, 1.), (&COS, -1.), (&SIN, -1.)] {
        for (b, &c) in zip(&mut buf, codes) {
            *b = values[c as usize];
        }
        buf[len..].fill(0.); // the transform uses `buf` as scratch
        fft.process_with_scratch(&mut buf, &mut spec, &mut scratch)
            .expect("buffer sizes match the plan");
        for (acc, x) in zip(&mut power, &spec) {
            *acc += sign * x.norm_sqr();
        }
    }

    // Transform back. `power` is real and symmetric (P[k] = P[fft_len - k]),
    // so the inverse transform equals the forward transform divided by fft_len.
    let half = power.len();
    buf[..half].copy_from_slice(&power);
    for k in half..fft_len {
        buf[k] = power[fft_len - k];
    }
    fft.process_with_scratch(&mut buf, &mut spec, &mut scratch)
        .expect("buffer sizes match the plan");

    // spec[d].re = fft_len * W(d). W(d) is a sum of terms that are each 0 or >= 1/2.
    // We use a threshold of 1/4 in case there's rounding error.
    #[expect(clippy::cast_precision_loss)]
    let threshold = 0.25 * fft_len as f32;
    spec[..len].iter().map(|x| x.re > threshold).collect()
}
