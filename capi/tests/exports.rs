//! The C exports against the Rust functions: the same bits, the right errors, four threads.

#[cfg(test)]
#[path = "../../tests/common/mod.rs"]
mod common;

use ricemath_spectral_core::{
    AxisKind, Complex, ComplexVariance, Direction, Float, Norm, RealKind, dft_direct, fft_batch_u,
    fft_scratch_len, fft_u, fftn_u, real_scratch_len, real_transform_u, rfft_u, transform_axes_u,
};
use ricemath_spectral_core_capi::{
    Detail, rm_spectralcore_dft_direct, rm_spectralcore_dft_direct_f32, rm_spectralcore_fft,
    rm_spectralcore_fft_batch_u, rm_spectralcore_fft_scratch_len, rm_spectralcore_fft_u,
    rm_spectralcore_fft_u_f32, rm_spectralcore_fftn_u, rm_spectralcore_next_fast_len,
    rm_spectralcore_polar, rm_spectralcore_real_scratch_len, rm_spectralcore_real_transform,
    rm_spectralcore_real_transform_u, rm_spectralcore_rfft_u, rm_spectralcore_transform_axes_u,
};

#[cfg(test)]
fn noise(n: usize, seed: u64) -> Vec<f64> {
    let mut s = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            f64::from(u32::try_from(s >> 33).unwrap()) / 2_147_483_648.0 - 1.0
        })
        .collect()
}

#[cfg(test)]
fn samples(n: usize, seed: u64) -> Vec<Complex<f64>> {
    noise(2 * n, seed)
        .chunks(2)
        .map(|p| Complex::new(p[0], p[1]))
        .collect()
}

#[cfg(test)]
fn bits(v: &[Complex<f64>]) -> Vec<(u64, u64)> {
    v.iter().map(|c| (c.re.to_bits(), c.im.to_bits())).collect()
}

#[cfg(test)]
fn vbits(v: &[ComplexVariance<f64>]) -> Vec<[u64; 3]> {
    v.iter()
        .map(|c| [c.re.to_bits(), c.im.to_bits(), c.covariance.to_bits()])
        .collect()
}

#[cfg(test)]
fn empty_detail() -> Detail {
    Detail {
        kind: -1,
        argument: [0; 32],
        reason: [0; 64],
    }
}

#[cfg(test)]
fn text(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == 0).unwrap();
    String::from_utf8(bytes[..end].to_vec()).unwrap()
}

#[test]
fn every_public_function_has_an_export() {
    let source = include_str!("../src/lib.rs");
    let public = [
        "dft_direct",
        "dft_direct_u",
        "fft",
        "fft_u",
        "rfft",
        "rfft_u",
        "irfft",
        "irfft_u",
        "real_transform",
        "inverse_real_transform",
        "real_transform_u",
        "fftn",
        "fftn_u",
        "fftfreq",
        "rfftfreq",
        "fftshift",
        "ifftshift",
        "transform_axes",
        "transform_axes_u",
        "fft_batch",
        "fft_batch_u",
        "polar",
    ];
    for name in public {
        for full in [
            format!("rm_spectralcore_{name}"),
            format!("rm_spectralcore_{name}_f32"),
        ] {
            assert!(
                source.contains(&format!("{full},")) || source.contains(&format!("{full}\n")),
                "{full}"
            );
        }
    }
    let plain = [
        "fft_scratch_len",
        "real_scratch_len",
        "fftn_scratch_len",
        "transform_axes_scratch_len",
        "fft_batch_scratch_len",
        "next_fast_len",
    ];
    for name in plain {
        assert!(
            source.contains(&format!("fn rm_spectralcore_{name}(")),
            "{name}"
        );
    }
}

#[test]
fn fixtures_through_the_exports_have_the_bits_of_the_rust_results() {
    for r in common::rows("dft") {
        let direction = if r.args[0] == "forward" {
            Direction::Forward
        } else {
            Direction::Inverse
        };
        let (code, norm) = match r.args[1] {
            "backward" => (0, Norm::Backward),
            "ortho" => (1, Norm::Ortho),
            _ => (2, Norm::Forward),
        };
        let v: Vec<f64> = common::list(r.args[2]);
        let x: Vec<Complex<f64>> = v.chunks(2).map(|p| Complex::new(p[0], p[1])).collect();
        let mut want = vec![Complex::ZERO; x.len()];
        dft_direct(&x, direction, norm, &mut want).unwrap();
        let mut got = vec![Complex::ZERO; x.len()];
        let dir = i32::from(direction == Direction::Inverse);
        // SAFETY: the pointers and the lengths come from live vectors that do not overlap.
        let status = unsafe {
            rm_spectralcore_dft_direct(
                x.as_ptr(),
                x.len(),
                dir,
                code,
                got.as_mut_ptr(),
                got.len(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(bits(&got), bits(&want));
        let x32: Vec<Complex<f32>> = x
            .iter()
            .map(|c| Complex::new(Float::from_f64(c.re), Float::from_f64(c.im)))
            .collect();
        let mut want32 = vec![Complex::ZERO; x.len()];
        dft_direct(&x32, direction, norm, &mut want32).unwrap();
        let mut got32 = vec![Complex::ZERO; x.len()];
        // SAFETY: as above.
        let status = unsafe {
            rm_spectralcore_dft_direct_f32(
                x32.as_ptr(),
                x32.len(),
                dir,
                code,
                got32.as_mut_ptr(),
                got32.len(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(got32, want32);
    }
}

#[test]
fn fft_uncertainty_export_has_the_bits_of_the_rust_results() {
    let n = 12;
    let x = samples(n, 1);
    let s: Vec<Complex<f64>> = samples(n, 2)
        .iter()
        .map(|c| Complex::new(c.re.abs(), c.im.abs()))
        .collect();
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
    let (mut want, mut wv) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
    fft_u(
        &x,
        &s,
        Direction::Forward,
        Norm::Ortho,
        &mut want,
        &mut wv,
        &mut scratch,
    )
    .unwrap();
    let (mut got, mut gv) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
    let mut d = empty_detail();
    // SAFETY: the pointers and the lengths come from live vectors that do not overlap.
    let status = unsafe {
        rm_spectralcore_fft_u(
            x.as_ptr(),
            n,
            s.as_ptr(),
            n,
            0,
            1,
            got.as_mut_ptr(),
            n,
            gv.as_mut_ptr(),
            n,
            scratch.as_mut_ptr(),
            scratch.len(),
            &raw mut d,
        )
    };
    assert_eq!((status, d.kind), (0, 0));
    assert_eq!((bits(&got), vbits(&gv)), (bits(&want), vbits(&wv)));
}

#[test]
fn rfft_uncertainty_export_has_the_bits_of_the_rust_results() {
    let n = 12;
    let x = samples(n, 1);
    let s: Vec<Complex<f64>> = samples(n, 2)
        .iter()
        .map(|c| Complex::new(c.re.abs(), c.im.abs()))
        .collect();
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
    let re: Vec<f64> = x.iter().map(|c| c.re).collect();
    let sr: Vec<f64> = s.iter().map(|c| c.re).collect();
    let m = n / 2 + 1;
    let (mut want, mut wv) = (vec![Complex::ZERO; m], vec![ComplexVariance::ZERO; m]);
    rfft_u(&re, &sr, Norm::Backward, &mut want, &mut wv, &mut scratch).unwrap();
    let (mut got, mut gv) = (vec![Complex::ZERO; m], vec![ComplexVariance::ZERO; m]);
    // SAFETY: as above.
    let status = unsafe {
        rm_spectralcore_rfft_u(
            re.as_ptr(),
            n,
            sr.as_ptr(),
            n,
            0,
            got.as_mut_ptr(),
            m,
            gv.as_mut_ptr(),
            m,
            scratch.as_mut_ptr(),
            scratch.len(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!((bits(&got), vbits(&gv)), (bits(&want), vbits(&wv)));
}

#[test]
fn real_uncertainty_export_has_the_bits_of_the_rust_results() {
    let n = 12;
    let re: Vec<f64> = samples(n, 1).iter().map(|c| c.re).collect();
    // One value of std_dev for all samples.
    let one = [0.25_f64];
    let mut sc = vec![Complex::ZERO; real_scratch_len(n, RealKind::Dct2)];
    let (mut w, mut ws) = (vec![0.0; n], vec![0.0; n]);
    real_transform_u(
        &re,
        &one,
        RealKind::Dct2,
        Norm::Ortho,
        &mut w,
        &mut ws,
        &mut sc,
    )
    .unwrap();
    let (mut g, mut gs) = (vec![0.0; n], vec![0.0; n]);
    // SAFETY: as above.
    let status = unsafe {
        rm_spectralcore_real_transform_u(
            re.as_ptr(),
            n,
            one.as_ptr(),
            1,
            1,
            1,
            g.as_mut_ptr(),
            n,
            gs.as_mut_ptr(),
            n,
            sc.as_mut_ptr(),
            sc.len(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(
        (
            g.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            gs.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
        ),
        (
            w.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            ws.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
        )
    );
}

#[test]
fn fftn_uncertainty_export_has_the_bits_of_the_rust_results() {
    let (shape, axes) = ([3_usize, 4], [0_usize, 1]);
    let x = samples(12, 5);
    let s = [Complex::new(0.5, 0.25)];
    let mut scratch = vec![Complex::ZERO; 64];
    let (mut w, mut wv) = (vec![Complex::ZERO; 12], vec![ComplexVariance::ZERO; 12]);
    fftn_u(
        &x,
        &s,
        &shape,
        &axes,
        (Direction::Forward, Norm::Backward),
        &mut w,
        &mut wv,
        &mut scratch,
    )
    .unwrap();
    let (mut g, mut gv) = (vec![Complex::ZERO; 12], vec![ComplexVariance::ZERO; 12]);
    // SAFETY: the pointers and the lengths come from live vectors and arrays that do not overlap.
    let status = unsafe {
        rm_spectralcore_fftn_u(
            x.as_ptr(),
            12,
            s.as_ptr(),
            1,
            shape.as_ptr(),
            2,
            axes.as_ptr(),
            2,
            0,
            0,
            g.as_mut_ptr(),
            12,
            gv.as_mut_ptr(),
            12,
            scratch.as_mut_ptr(),
            64,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!((bits(&g), vbits(&gv)), (bits(&w), vbits(&wv)));
}

#[test]
fn mixed_axes_uncertainty_export_has_the_bits_of_the_rust_results() {
    let shape = [3_usize, 4];
    let x = samples(12, 5);
    let s = [Complex::new(0.5, 0.25)];
    let mut scratch = vec![Complex::ZERO; 64];
    let kinds = [
        AxisKind::Real(RealKind::Dst2),
        AxisKind::Fourier(Direction::Inverse),
    ];
    let codes = [3 + 5, 2];
    let (mut w, mut wv) = (vec![Complex::ZERO; 12], vec![ComplexVariance::ZERO; 12]);
    transform_axes_u(
        &x,
        &s,
        &shape,
        &kinds,
        Norm::Ortho,
        &mut w,
        &mut wv,
        &mut scratch,
    )
    .unwrap();
    let (mut g, mut gv) = (vec![Complex::ZERO; 12], vec![ComplexVariance::ZERO; 12]);
    // SAFETY: as above.
    let status = unsafe {
        rm_spectralcore_transform_axes_u(
            x.as_ptr(),
            12,
            s.as_ptr(),
            1,
            shape.as_ptr(),
            2,
            codes.as_ptr(),
            2,
            1,
            g.as_mut_ptr(),
            12,
            gv.as_mut_ptr(),
            12,
            scratch.as_mut_ptr(),
            64,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!((bits(&g), vbits(&gv)), (bits(&w), vbits(&wv)));
}

#[test]
fn batch_uncertainty_export_has_the_bits_of_the_rust_results() {
    let x = samples(12, 5);
    let s = [Complex::new(0.5, 0.25)];
    let mut scratch = vec![Complex::ZERO; 128];
    let offsets = [0_usize, 5, 12];
    let (mut w, mut wv) = (vec![Complex::ZERO; 12], vec![ComplexVariance::ZERO; 12]);
    fft_batch_u(
        &x,
        &s,
        &offsets,
        Direction::Forward,
        Norm::Backward,
        &mut w,
        &mut wv,
        &mut scratch,
    )
    .unwrap();
    let (mut g, mut gv) = (vec![Complex::ZERO; 12], vec![ComplexVariance::ZERO; 12]);
    // SAFETY: as above.
    let status = unsafe {
        rm_spectralcore_fft_batch_u(
            x.as_ptr(),
            12,
            s.as_ptr(),
            1,
            offsets.as_ptr(),
            3,
            0,
            0,
            g.as_mut_ptr(),
            12,
            gv.as_mut_ptr(),
            12,
            scratch.as_mut_ptr(),
            128,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!((bits(&g), vbits(&gv)), (bits(&w), vbits(&wv)));
}

#[test]
fn a_null_pointer_gives_its_status_and_changes_no_output() {
    let x = samples(4, 7);
    let mut out = vec![Complex::new(9.0, 9.0); 4];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    let mut d = empty_detail();
    // SAFETY: `x` is null with a length of 4 on purpose: the export must refuse it.
    let status = unsafe {
        rm_spectralcore_fft(
            core::ptr::null(),
            4,
            0,
            0,
            out.as_mut_ptr(),
            4,
            scratch.as_mut_ptr(),
            scratch.len(),
            &raw mut d,
        )
    };
    assert_eq!((status, d.kind, text(&d.argument)), (4, 4, "x".to_string()));
    assert!(out.iter().all(|c| *c == Complex::new(9.0, 9.0)));
    drop(x);
}

#[test]
fn negative_std_dev_gives_status_and_detail_and_writes_no_output() {
    let x = samples(4, 8);
    let bad = [Complex::new(-0.1, 0.1)];
    let mut out = vec![Complex::new(9.0, 9.0); 4];
    let mut var = vec![
        ComplexVariance {
            re: 9.0,
            im: 9.0,
            covariance: 9.0
        };
        4
    ];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    let mut d = empty_detail();
    // A negative std_dev: an input error that names std_dev.
    // SAFETY: the pointers and the lengths come from live vectors that do not overlap.
    let status = unsafe {
        rm_spectralcore_fft_u(
            x.as_ptr(),
            4,
            bad.as_ptr(),
            1,
            0,
            0,
            out.as_mut_ptr(),
            4,
            var.as_mut_ptr(),
            4,
            scratch.as_mut_ptr(),
            scratch.len(),
            &raw mut d,
        )
    };
    assert_eq!(
        (status, d.kind, text(&d.argument)),
        (1, 1, "std_dev".to_string())
    );
    assert!(out.iter().all(|c| *c == Complex::new(9.0, 9.0)));
    assert!(var.iter().all(|v| v.re.to_bits() == 9.0_f64.to_bits()));
}

#[test]
fn invalid_direction_gives_status_and_detail_and_writes_no_output() {
    let x = samples(4, 8);
    let good = [Complex::new(0.1, 0.1)];
    let mut out = vec![Complex::new(9.0, 9.0); 4];
    let mut var = vec![ComplexVariance::ZERO; 4];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    let mut d = empty_detail();
    // SAFETY: as above.
    let status = unsafe {
        rm_spectralcore_fft_u(
            x.as_ptr(),
            4,
            good.as_ptr(),
            1,
            7,
            0,
            out.as_mut_ptr(),
            4,
            var.as_mut_ptr(),
            4,
            scratch.as_mut_ptr(),
            scratch.len(),
            &raw mut d,
        )
    };
    assert_eq!((status, text(&d.argument)), (1, "direction".to_string()));
    assert!(out.iter().all(|c| *c == Complex::new(9.0, 9.0)));
    assert_eq!(vbits(&var), vbits(&[ComplexVariance::ZERO; 4]));
}

#[test]
fn wrong_output_length_gives_status_and_detail_and_writes_no_output() {
    let x = samples(4, 8);
    let good = [Complex::new(0.1, 0.1)];
    let mut out = vec![Complex::new(9.0, 9.0); 4];
    let mut var = vec![ComplexVariance::ZERO; 4];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    let mut d = empty_detail();
    // SAFETY: as above.
    let status = unsafe {
        rm_spectralcore_fft_u(
            x.as_ptr(),
            4,
            good.as_ptr(),
            1,
            0,
            0,
            out.as_mut_ptr(),
            3,
            var.as_mut_ptr(),
            4,
            scratch.as_mut_ptr(),
            scratch.len(),
            &raw mut d,
        )
    };
    assert_eq!(
        (status, d.kind, text(&d.argument)),
        (2, 2, "out".to_string())
    );
    assert!(text(&d.reason).contains("expected 4"));
    assert!(out.iter().all(|c| *c == Complex::new(9.0, 9.0)));
}

#[test]
fn nonfinite_std_dev_f32_writes_no_output_without_detail() {
    let x32 = [Complex::new(1.0_f32, 0.0)];
    let mut out32 = [Complex::new(5.0_f32, 5.0)];
    let mut var32 = [ComplexVariance {
        re: 5.0_f32,
        im: 5.0,
        covariance: 5.0,
    }];
    let neg = [Complex::new(f32::NAN, 0.0)];
    let mut sc32 = [Complex::<f32>::ZERO; 8];
    // SAFETY: as above.
    let status = unsafe {
        rm_spectralcore_fft_u_f32(
            x32.as_ptr(),
            1,
            neg.as_ptr(),
            1,
            0,
            0,
            out32.as_mut_ptr(),
            1,
            var32.as_mut_ptr(),
            1,
            sc32.as_mut_ptr(),
            8,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 1);
    assert_eq!(out32[0], Complex::new(5.0, 5.0));
}

#[test]
fn polar_rejects_value_within_uncertainty_and_writes_no_output() {
    let mut d = empty_detail();
    let mut p = [0.0_f64; 4];
    let v = ComplexVariance {
        re: 1.0,
        im: 1.0,
        covariance: 0.0,
    };
    // SAFETY: `p` has room for the four numbers of a polar result.
    let status = unsafe {
        rm_spectralcore_polar(Complex::new(0.1, 0.0), v, p.as_mut_ptr().cast(), &raw mut d)
    };
    assert_eq!((status, text(&d.argument)), (1, "value".to_string()));
    assert_eq!(p, [0.0; 4]);
}

#[test]
fn length_exports_return_the_expected_results() {
    let mut d = empty_detail();
    let mut m = 0_usize;
    // SAFETY: `m` is one `usize`.
    let status = unsafe { rm_spectralcore_next_fast_len(7, &raw mut m, &raw mut d) };
    assert_eq!((status, m), (0, 8));
    assert_eq!(rm_spectralcore_fft_scratch_len(8), fft_scratch_len(8));
    assert_eq!(rm_spectralcore_real_scratch_len(8, 99), 0);
}

#[test]
fn four_threads_get_the_same_bits() {
    let x = samples(30, 11);
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(30)];
    let mut want = vec![Complex::ZERO; 30];
    ricemath_spectral_core::fft(
        &x,
        Direction::Forward,
        Norm::Backward,
        &mut want,
        &mut scratch,
    )
    .unwrap();
    let want = bits(&want);
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    for _ in 0..50 {
                        let mut out = vec![Complex::ZERO; 30];
                        let mut sc = vec![Complex::ZERO; fft_scratch_len(30)];
                        let mut d = empty_detail();
                        // SAFETY: the pointers and the lengths come from this thread's own vectors.
                        let status = unsafe {
                            rm_spectralcore_fft(
                                x.as_ptr(),
                                30,
                                0,
                                0,
                                out.as_mut_ptr(),
                                30,
                                sc.as_mut_ptr(),
                                sc.len(),
                                &raw mut d,
                            )
                        };
                        assert_eq!(status, 0);
                        assert_eq!(bits(&out), want);
                    }
                })
            })
            .collect();
        for job in jobs {
            job.join().unwrap();
        }
    });
}

#[cfg(test)]
fn hostile_dft(
    x: *const Complex<f64>,
    direction: i32,
    norm: i32,
    out: *mut Complex<f64>,
    out_len: usize,
) -> i32 {
    // SAFETY: `x` holds 4 numbers or is null on purpose, `out` holds 4; `detail` is null (allowed).
    unsafe {
        rm_spectralcore_dft_direct(x, 4, direction, norm, out, out_len, core::ptr::null_mut())
    }
}

#[cfg(test)]
fn hostile_fast_len(n: usize, with_out: bool) -> i32 {
    let mut m = 0_usize;
    let out = if with_out {
        &raw mut m
    } else {
        core::ptr::null_mut()
    };
    // SAFETY: `out` is null on purpose or points to one `usize`; `detail` is null (allowed).
    unsafe { rm_spectralcore_next_fast_len(n, out, core::ptr::null_mut()) }
}

// The C unwind boundary. A panic that reaches an `extern "C"` function aborts the process, so a
// test that returns shows that none crossed. The library holds no induced-panic hook, so the check
// has two parts: a source audit of every export, and hostile calls under `catch_unwind`.
#[test]
fn unwind_boundary() {
    let src = include_str!("../src/lib.rs");
    // Audit: the macro is the only generator of the value exports, and it wraps the body in `finish`.
    assert_eq!(src.matches("pub unsafe extern \"C\" fn $n(").count(), 1);
    assert!(src.contains("finish(detail, || $body)"));
    let generated = src.lines().filter(|l| l.starts_with("export!(")).count();
    assert_eq!(generated, 33, "every generated export is audited");
    // The hand-written exports: 7 scratch lengths (no panic path: no allocation, checked slices)
    // and `next_fast_len`, which uses `finish`.
    let hand = src
        .lines()
        .filter(|l| l.contains("extern \"C\" fn rm_spectralcore_"))
        .count();
    assert_eq!(hand, 8, "hand-written exports: 7 lengths, next_fast_len");
    let tail = &src[src.find("fn rm_spectralcore_next_fast_len").unwrap()..];
    assert!(tail.contains("finish(detail, ||"));

    // Controlled hostile calls: none unwinds into the test, each gives a status.
    let caught = std::panic::catch_unwind(|| {
        let mut out = vec![Complex::new(9.0, 9.0); 4];
        let x = samples(4, 3);
        let (xp, op) = (x.as_ptr(), out.as_mut_ptr());
        let statuses = vec![
            hostile_dft(xp, 7, 0, op, 4),
            hostile_dft(xp, 0, 99, op, 4),
            hostile_dft(core::ptr::null(), 0, 0, op, 4),
            hostile_dft(xp, 0, 0, op, 3),
            hostile_fast_len(usize::MAX, true),
            hostile_fast_len(7, false),
        ];
        assert!(out.iter().all(|c| *c == Complex::new(9.0, 9.0)));
        statuses
    });
    let statuses = caught.expect("no panic crosses the C boundary");
    assert!(statuses.iter().all(|s| (1..=5).contains(s)), "{statuses:?}");
    assert_eq!(rm_spectralcore_real_scratch_len(8, 99), 0);
}

#[cfg(test)]
fn fresh_rows(function: &str) -> Vec<Vec<String>> {
    let text = include_str!("../../tests/sverif/generated/fresh_points.tsv");
    let rows: Vec<Vec<String>> = text
        .lines()
        .skip(2)
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .filter(|c| c[0] == function)
        .collect();
    // Twenty points, spread over the whole family.
    let step = rows.len() / 20;
    assert!(step >= 1, "{function} has fewer than twenty fresh points");
    rows.into_iter().step_by(step).take(20).collect()
}

#[cfg(test)]
fn floats(text: &str) -> Vec<f64> {
    text.split(',').map(|v| v.parse().unwrap()).collect()
}

// Twenty fresh oracle points of the two families that take a requested transform: the C exports
// stay within the route tolerance (8 eps for dft, 48 eps for the real transforms) of the oracle.
#[test]
fn fresh_families() {
    dft_points();
    real_points();
}

#[cfg(test)]
fn dft_points() {
    let dft = fresh_rows("dft");
    assert_eq!(dft.len(), 20);
    for c in &dft {
        let args: Vec<&str> = c[1].split(';').collect();
        let dir = i32::from(args[0] != "forward");
        let code = match args[1] {
            "backward" => 0,
            "ortho" => 1,
            _ => 2,
        };
        let v = floats(args[2]);
        let want = floats(&c[2]);
        let scale: f64 = c[4].parse().unwrap();
        let x: Vec<Complex<f64>> = v.chunks(2).map(|p| Complex::new(p[0], p[1])).collect();
        let mut got = vec![Complex::ZERO; x.len()];
        // SAFETY: the pointers and the lengths come from live vectors that do not overlap.
        let status = unsafe {
            rm_spectralcore_dft_direct(
                x.as_ptr(),
                x.len(),
                dir,
                code,
                got.as_mut_ptr(),
                got.len(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        let limit = 8.0 * f64::EPSILON * scale;
        let flat: Vec<f64> = got.iter().flat_map(|z| [z.re, z.im]).collect();
        assert_eq!(flat.len(), want.len());
        for (g, e) in flat.iter().zip(&want) {
            assert!((g - e).abs() <= limit, "dft f64: {g} {e} {limit}");
        }
        let x32: Vec<Complex<f32>> = x
            .iter()
            .map(|z| Complex::new(Float::from_f64(z.re), Float::from_f64(z.im)))
            .collect();
        let mut got32 = vec![Complex::<f32>::ZERO; x.len()];
        // SAFETY: as above.
        let status = unsafe {
            rm_spectralcore_dft_direct_f32(
                x32.as_ptr(),
                x32.len(),
                dir,
                code,
                got32.as_mut_ptr(),
                got32.len(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        let limit32 = 8.0 * f64::from(f32::EPSILON) * scale;
        let flat32: Vec<f64> = got32
            .iter()
            .flat_map(|z| [f64::from(z.re), f64::from(z.im)])
            .collect();
        for (g, e) in flat32.iter().zip(&want) {
            assert!((g - e).abs() <= limit32, "dft f32: {g} {e} {limit32}");
        }
    }
}

/// One row of `tests/sverif/generated/fresh_points.tsv`: arguments, oracle value, scale.
#[cfg(test)]
fn fresh(function: &str) -> Vec<(Vec<&'static str>, Vec<f64>, f64)> {
    let text = include_str!("../../tests/sverif/generated/fresh_points.tsv");
    let found: Vec<_> = text
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&'static str> = line.split('\t').collect();
            (c[0] == function).then(|| {
                (
                    c[1].split(';').collect(),
                    common::list(c[2]),
                    c[4].parse().unwrap(),
                )
            })
        })
        .collect();
    assert!(found.len() >= 10, "{function}: fewer than ten fresh points");
    found
}

/// Given the fresh dft points, when the C export runs, then it has the bits of the Rust function
/// (a bit check, not a tolerance check) and is within the Rust oracle limit.
#[test]
fn fresh_points_through_the_exports_have_the_bits_of_the_rust_results() {
    for (args, oracle, scale) in fresh("dft") {
        let direction = if args[0] == "forward" {
            Direction::Forward
        } else {
            Direction::Inverse
        };
        let (code, norm) = match args[1] {
            "backward" => (0, Norm::Backward),
            "ortho" => (1, Norm::Ortho),
            _ => (2, Norm::Forward),
        };
        let v: Vec<f64> = common::list(args[2]);
        let x: Vec<Complex<f64>> = v.chunks(2).map(|p| Complex::new(p[0], p[1])).collect();
        let mut want = vec![Complex::ZERO; x.len()];
        dft_direct(&x, direction, norm, &mut want).unwrap();
        let mut got = vec![Complex::ZERO; x.len()];
        // SAFETY: the pointers and the lengths come from live vectors that do not overlap.
        let status = unsafe {
            rm_spectralcore_dft_direct(
                x.as_ptr(),
                x.len(),
                i32::from(direction == Direction::Inverse),
                code,
                got.as_mut_ptr(),
                got.len(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(bits(&got), bits(&want));
        let limit = 8.0 * f64::EPSILON * scale;
        for (c, o) in got.iter().flat_map(|c| [c.re, c.im]).zip(&oracle) {
            assert!((c - o).abs() <= limit, "{c} {o} {limit}");
        }
    }
}

#[cfg(test)]
fn real_points() {
    let real = fresh_rows("real_transform");
    assert_eq!(real.len(), 20);
    for c in &real {
        let args: Vec<&str> = c[1].split(';').collect();
        let kind: i32 = match args[0] {
            "dct1" => 0,
            "dct2" => 1,
            "dct3" => 2,
            "dct4" => 3,
            "dst1" => 4,
            "dst2" => 5,
            "dst3" => 6,
            _ => 7,
        };
        let x = floats(args[1]);
        let want = floats(&c[2]);
        let scale: f64 = c[4].parse().unwrap();
        let mut got = vec![0.0_f64; x.len()];
        let mut scratch =
            vec![Complex::<f64>::ZERO; rm_spectralcore_real_scratch_len(x.len(), kind)];
        // SAFETY: the pointers and the lengths come from live vectors that do not overlap.
        let status = unsafe {
            rm_spectralcore_real_transform(
                x.as_ptr(),
                x.len(),
                kind,
                0,
                got.as_mut_ptr(),
                got.len(),
                scratch.as_mut_ptr(),
                scratch.len(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        let limit = 48.0 * f64::EPSILON * scale;
        for (g, e) in got.iter().zip(&want) {
            assert!((g - e).abs() <= limit, "{}: {g} {e} {limit}", args[0]);
        }
    }
}

/// Given NaN, zero length, a short output and overflow, when the C exports run, then the status,
/// kind and argument are the ones of the error table (`cross_binding_errors`). A short caller buffer is
/// the `out` length case; it is the only buffer the C ABI lets the caller size.
#[test]
fn nan_zero_length_short_output_and_overflow_give_their_status_and_argument() {
    let nan = [Complex::new(f64::NAN, 0.0)];
    let mut out = [Complex::ZERO; 4];
    let mut d = empty_detail();
    // SAFETY: the pointers and the lengths come from live arrays.
    let status = unsafe {
        rm_spectralcore_dft_direct(nan.as_ptr(), 1, 0, 0, out.as_mut_ptr(), 1, &raw mut d)
    };
    assert_eq!((status, text(&d.argument)), (1, "x".to_string()));
    let mut d = empty_detail();
    // SAFETY: a zero length with a live pointer.
    let status = unsafe {
        rm_spectralcore_dft_direct(nan.as_ptr(), 0, 0, 0, out.as_mut_ptr(), 0, &raw mut d)
    };
    assert_eq!((status, text(&d.argument)), (2, "x".to_string()));
    let x = [Complex::new(1.0, 0.0); 4];
    let mut d = empty_detail();
    // SAFETY: as above.
    let status =
        unsafe { rm_spectralcore_dft_direct(x.as_ptr(), 4, 0, 0, out.as_mut_ptr(), 2, &raw mut d) };
    assert_eq!((status, text(&d.argument)), (2, "out".to_string()));
    let (mut m, mut d) = (0_usize, empty_detail());
    // SAFETY: `m` and `d` are live.
    let status = unsafe { rm_spectralcore_next_fast_len(usize::MAX, &raw mut m, &raw mut d) };
    assert_eq!((status, d.kind), (3, 3));
}

#[test]
fn fresh_rfft_matches_oracle_and_native_bits() {
    for (args, oracle, scale) in fresh("rfft") {
        let x: Vec<f64> = common::list(args[0]);
        let mut want = vec![Complex::ZERO; x.len() / 2 + 1];
        let mut got = want.clone();
        let mut scratch = vec![Complex::ZERO; rm_spectralcore_fft_scratch_len(x.len())];
        ricemath_spectral_core::rfft(&x, Norm::Backward, &mut want, &mut scratch).unwrap();
        // SAFETY: all buffers are live, aligned and disjoint, with their actual lengths.
        let status = unsafe {
            ricemath_spectral_core_capi::rm_spectralcore_rfft(
                x.as_ptr(),
                x.len(),
                0,
                got.as_mut_ptr(),
                got.len(),
                scratch.as_mut_ptr(),
                scratch.len(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(bits(&got), bits(&want));
        for (g, w) in got.iter().flat_map(|c| [c.re, c.im]).zip(oracle) {
            assert!((g - w).abs() <= 16.0 * f64::EPSILON * scale);
        }
    }
}

#[test]
fn fresh_polar_matches_oracle_and_native_bits() {
    for (args, oracle, _) in fresh("polar") {
        let a: Vec<f64> = args.iter().map(|s| s.parse().unwrap()).collect();
        let value = Complex::new(a[0], a[1]);
        let variance = ComplexVariance {
            re: a[2],
            im: a[3],
            covariance: a[4],
        };
        let want = ricemath_spectral_core::polar(value, variance).unwrap();
        let mut got = want;
        assert_eq!(
            // SAFETY: got is one live, aligned and exclusively writable output object.
            unsafe { rm_spectralcore_polar(value, variance, &raw mut got, core::ptr::null_mut()) },
            0
        );
        let actual = [
            got.amplitude,
            got.amplitude_std_dev,
            got.phase,
            got.phase_std_dev,
        ];
        let native = [
            want.amplitude,
            want.amplitude_std_dev,
            want.phase,
            want.phase_std_dev,
        ];
        for ((g, n), w) in actual.into_iter().zip(native).zip(oracle) {
            assert_eq!(g.to_bits(), n.to_bits());
            assert!((g - w).abs() <= 1e-14 * (1.0 + w.abs()));
        }
    }
}
