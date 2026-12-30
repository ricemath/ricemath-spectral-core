//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_spectral_core::*;

const CASES: u32 = 2000;
/// A transform of length `n` has an error of a few units of `EPS * log2(n)` times the largest value. The
/// lengths here are at most 8 and the values at most 10, so `1e-13` of the largest value has a wide margin.
const TOLERANCE: f64 = 1e-13;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// Eight numbers in `-10..10`.
fn law8(seed: u64, check: impl Fn([f64; 8])) {
    law(seed, [(-10.0, 10.0); 8], check);
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// `got` and `want` agree within `TOLERANCE` times the largest value of `want`.
fn same(what: &str, got: &[f64], want: &[f64]) {
    let top = want.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= TOLERANCE * top,
            "{what}[{i}]: {g:e}, not {w:e}"
        );
    }
}

fn flat(list: &[Complex<f64>]) -> Vec<f64> {
    list.iter().flat_map(|v| [v.re, v.im]).collect()
}

/// `n` complex numbers from the eight numbers.
fn zs(v: &[f64; 8], n: usize) -> Vec<Complex<f64>> {
    (0..n)
        .map(|i| Complex {
            re: v[i % 8] + 0.1 * f64::from(u32::try_from(i).unwrap()),
            im: v[(3 * i + 1) % 8],
        })
        .collect()
}

fn zero(n: usize) -> Vec<Complex<f64>> {
    vec![Complex { re: 0.0, im: 0.0 }; n]
}

fn transform(x: &[Complex<f64>], d: Direction, norm: Norm) -> Vec<Complex<f64>> {
    let mut out = zero(x.len());
    fft(x, d, norm, &mut out, &mut zero(fft_scratch_len(x.len()))).unwrap();
    out
}

#[test]
fn the_fft_and_its_inverse_give_back_the_signal() {
    law8(13, |v| {
        let x = zs(&v, 6);
        let back = transform(
            &transform(&x, Direction::Forward, Norm::Backward),
            Direction::Inverse,
            Norm::Backward,
        );
        same("fft round trip", &flat(&back), &flat(&x));
    });
}

#[test]
fn the_ortho_transform_keeps_the_energy() {
    law8(17, |v| {
        let x = zs(&v, 7);
        let y = transform(&x, Direction::Forward, Norm::Ortho);
        let energy = |l: &[Complex<f64>]| l.iter().map(|c| c.re * c.re + c.im * c.im).sum::<f64>();
        close("energy", energy(&y), energy(&x), 1e-12);
    });
}

#[test]
fn the_transform_is_linear_and_follows_a_scale() {
    law8(19, |v| {
        let x = zs(&v, 5);
        let scaled: Vec<_> = x
            .iter()
            .map(|c| Complex {
                re: 3.0 * c.re,
                im: 3.0 * c.im,
            })
            .collect();
        let a = flat(&transform(&scaled, Direction::Forward, Norm::Backward));
        let b: Vec<f64> = flat(&transform(&x, Direction::Forward, Norm::Backward))
            .iter()
            .map(|t| 3.0 * t)
            .collect();
        same("scale", &a, &b);
    });
}

#[test]
fn fft_agrees_with_the_direct_sum_and_with_a_batch_of_one() {
    law8(23, |v| {
        let x = zs(&v, 9);
        let fast = transform(&x, Direction::Forward, Norm::Backward);
        let mut direct = zero(9);
        dft_direct(&x, Direction::Forward, Norm::Backward, &mut direct).unwrap();
        same("dft_direct", &flat(&fast), &flat(&direct));
        let mut batch = zero(9);
        fft_batch(
            &x,
            &[0, 9],
            Direction::Forward,
            Norm::Backward,
            &mut batch,
            &mut zero(64),
        )
        .unwrap();
        same("fft_batch", &flat(&fast), &flat(&batch));
    });
}

#[test]
fn rfft_is_the_half_of_the_fft_and_irfft_is_its_inverse() {
    law8(29, |v| {
        let x: Vec<f64> = v[..6].to_vec();
        let mut half = zero(4);
        rfft(&x, Norm::Backward, &mut half, &mut zero(64)).unwrap();
        let full = transform(
            &x.iter()
                .map(|&re| Complex { re, im: 0.0 })
                .collect::<Vec<_>>(),
            Direction::Forward,
            Norm::Backward,
        );
        same("rfft", &flat(&half), &flat(&full[..4]));
        let mut back = vec![0.0; 6];
        irfft(&half, Norm::Backward, &mut back, &mut zero(64)).unwrap();
        same("irfft", &back, &x);
    });
}

#[test]
fn each_real_transform_has_an_inverse() {
    law8(31, |v| {
        for kind in [
            RealKind::Dct1,
            RealKind::Dct2,
            RealKind::Dct3,
            RealKind::Dct4,
        ] {
            let x = v[..5].to_vec();
            let (mut y, mut back) = (vec![0.0; 5], vec![0.0; 5]);
            let mut scratch = zero(real_scratch_len(5, kind) + 64);
            real_transform(&x, kind, Norm::Backward, &mut y, &mut scratch).unwrap();
            inverse_real_transform(&y, kind, Norm::Backward, &mut back, &mut scratch).unwrap();
            same("real transform round trip", &back, &x);
        }
    });
}

#[test]
fn several_axes_round_trip_and_agree_with_the_mixed_form() {
    law8(37, |v| {
        let x = zs(&v, 6);
        let (shape, axes) = ([2, 3], [0, 1]);
        let mut scratch = zero(128);
        let (mut y, mut back, mut mixed) = (zero(6), zero(6), zero(6));
        fftn(
            &x,
            &shape,
            &axes,
            Direction::Forward,
            Norm::Backward,
            &mut y,
            &mut scratch,
        )
        .unwrap();
        fftn(
            &y,
            &shape,
            &axes,
            Direction::Inverse,
            Norm::Backward,
            &mut back,
            &mut scratch,
        )
        .unwrap();
        same("fftn round trip", &flat(&back), &flat(&x));
        let kinds = [AxisKind::Fourier(Direction::Forward); 2];
        transform_axes(&x, &shape, &kinds, Norm::Backward, &mut mixed, &mut scratch).unwrap();
        same("transform_axes", &flat(&mixed), &flat(&y));
        let real: Vec<f64> = v[..6].to_vec();
        let (mut half, mut again) = (zero(4), vec![0.0; 6]);
        rfftn(
            &real,
            &shape,
            &axes,
            Norm::Backward,
            &mut half,
            &mut scratch,
        )
        .unwrap();
        irfftn(
            &half,
            &shape,
            &axes,
            Norm::Backward,
            &mut again,
            &mut scratch,
        )
        .unwrap();
        same("rfftn round trip", &again, &real);
    });
}

#[test]
fn the_shift_and_its_inverse_cancel_exactly() {
    law8(41, |v| {
        let mut x = v.to_vec();
        fftshift(&mut x, &[2, 4], &[0, 1]).unwrap();
        ifftshift(&mut x, &[2, 4], &[0, 1]).unwrap();
        assert_eq!(x, v.to_vec());
    });
}

#[test]
fn the_frequencies_are_odd_and_the_half_list_is_a_prefix() {
    law(43, [(0.01, 100.0)], |[spacing]| {
        let (mut all, mut half) = ([0.0; 7], [0.0; 4]);
        fftfreq(spacing, &mut all).unwrap();
        rfftfreq(7, spacing, &mut half).unwrap();
        for k in 1..7 {
            assert_eq!(all[k], -all[7 - k], "fftfreq odd symmetry at {k}");
        }
        assert_eq!(&all[..4], &half[..]);
    });
}

#[test]
fn hartley_and_walsh_hadamard_have_inverses() {
    law8(47, |v| {
        let x = v[..7].to_vec();
        let (mut y, mut back) = (vec![0.0; 7], vec![0.0; 7]);
        hartley(&x, Norm::Ortho, &mut y).unwrap();
        inverse_hartley(&y, Norm::Ortho, &mut back).unwrap();
        same("hartley", &back, &v[..7]);
        for order in [WalshOrder::Natural, WalshOrder::Sequency] {
            let (mut w, mut again) = (vec![0.0; 8], vec![0.0; 8]);
            walsh_hadamard(&v, order, Norm::Backward, &mut w).unwrap();
            inverse_walsh_hadamard(&w, order, Norm::Backward, &mut again).unwrap();
            same("walsh_hadamard", &again, &v);
        }
    });
}

#[test]
fn the_mdct_blocks_add_up_to_the_signal() {
    // The sine window has `w[n]^2 + w[n+N]^2 = 1`. Two overlapping blocks give back the middle of the signal.
    law8(53, |v| {
        let n = 4_usize;
        let window: Vec<f64> = (0..2 * n)
            .map(|i| {
                (core::f64::consts::PI * (f64::from(u32::try_from(i).unwrap()) + 0.5) / 8.0).sin()
            })
            .collect();
        let signal: Vec<f64> = [v.to_vec(), v.to_vec()].concat()[..12].to_vec();
        let block = |start: usize| {
            let (mut c, mut y) = (vec![0.0; n], vec![0.0; 2 * n]);
            mdct(&signal[start..start + 2 * n], &window, &mut c).unwrap();
            imdct(&c, &window, &mut y).unwrap();
            y
        };
        let (a, b) = (block(0), block(n));
        let middle: Vec<f64> = (0..n).map(|i| a[n + i] + b[i]).collect();
        same("mdct overlap", &middle, &signal[n..2 * n]);
    });
}

#[test]
fn the_amplitude_is_the_length_and_follows_a_scale() {
    law(
        59,
        [(1.0, 10.0), (-10.0, 10.0), (0.5, 4.0)],
        |[re, im, k]| {
            let variance = ComplexVariance {
                re: 0.01,
                im: 0.02,
                covariance: 0.001,
            };
            let p = polar(Complex { re, im }, variance).unwrap();
            close("amplitude", p.amplitude, re.hypot(im), 1e-12);
            let scaled = ComplexVariance {
                re: k * k * 0.01,
                im: k * k * 0.02,
                covariance: k * k * 0.001,
            };
            let q = polar(
                Complex {
                    re: k * re,
                    im: k * im,
                },
                scaled,
            )
            .unwrap();
            close("scaled amplitude", q.amplitude, k * p.amplitude, 1e-12);
            close(
                "scaled amplitude uncertainty",
                q.amplitude_std_dev,
                k * p.amplitude_std_dev,
                1e-9,
            );
        },
    );
}

#[test]
fn the_next_fast_length_is_an_order_and_a_fixed_point() {
    law(61, [(1.0, 5000.0)], |[n]| {
        let n: usize = format!("{n:.0}").parse().unwrap();
        let m = next_fast_len(n).unwrap();
        assert!(
            m >= n && next_fast_len(m).unwrap() == m,
            "next_fast_len({n}) = {m}"
        );
    });
}
