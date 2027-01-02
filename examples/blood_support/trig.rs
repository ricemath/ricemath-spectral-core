//! Embedded trig replay inputs. Results are always computed by the Rust library.
//!
//! A line is the function name, each input and the result. A float is its bits in hexadecimal,
//! an integer is a decimal number and a list joins its values with `,`. The result of a function with
//! a standard uncertainty is `out;std_out`. An error is `error:` and its text.
use ricemath_spectral_core::{
    Error, Norm, WalshOrder, hartley, hartley_u, imdct, imdct_u, inverse_hartley,
    inverse_walsh_hadamard, inverse_walsh_hadamard_u, mdct, mdct_u, walsh_hadamard,
    walsh_hadamard_u,
};

const NORMS: [(Norm, &str); 3] = [
    (Norm::Backward, "backward"),
    (Norm::Ortho, "ortho"),
    (Norm::Forward, "forward"),
];
const ORDERS: [(WalshOrder, &str); 2] = [
    (WalshOrder::Natural, "natural"),
    (WalshOrder::Sequency, "sequency"),
];

pub(super) fn append(t: &mut String) -> core::fmt::Result {
    cases64::all(t)?;
    cases32::all(t)
}

macro_rules! precision {
    ($m:ident, $t:ty, $sfx:literal, $w:literal) => {
        mod $m {
            use super::{Error, NORMS, ORDERS};
            use super::{Norm, WalshOrder};
            use super::{
                hartley, hartley_u, imdct, imdct_u, inverse_hartley, inverse_walsh_hadamard,
                inverse_walsh_hadamard_u, mdct, mdct_u, walsh_hadamard, walsh_hadamard_u,
            };
            use core::fmt::Write as _;

            const SAMPLES: [&[$t]; 5] = [
                &[0.46875],
                &[-2.28125, -3.53125],
                &[0.359375, 3.6875, -1.703125, -1.5625],
                &[0.140625, 0.71875, 2.90625, 0.796875, -3.765625],
                &[
                    -2.015625, 0.65625, 1.640625, 2.078125, 1.015625, 2.296875, -0.828125,
                    -0.828125,
                ],
            ];
            const EVEN: [&[$t]; 3] = [
                &[2.890625, -2.171875],
                &[0.359375, 3.6875, -1.703125, -1.5625],
                &[
                    -2.015625, 0.65625, 1.640625, 2.078125, 1.015625, 2.296875, -0.828125,
                    -0.828125,
                ],
            ];
            const SD: [&[$t]; 2] = [&[0.25], &[0.25, 0.75]];

            fn bits(x: $t) -> String {
                format!("{:0w$x}", x.to_bits(), w = $w)
            }
            fn list(x: &[$t]) -> String {
                x.iter().map(|v| bits(*v)).collect::<Vec<_>>().join(",")
            }
            fn text(r: Result<(), Error>, out: &[$t], sd: Option<&[$t]>) -> String {
                match r {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => match sd {
                        Some(s) => format!("{};{}", list(out), list(s)),
                        None => list(out),
                    },
                }
            }
            fn name(base: &str) -> String {
                format!("{base}{}", $sfx)
            }
            fn window(n: usize) -> Vec<$t> {
                [0.5, 1.0, 0.75, 0.25]
                    .iter()
                    .copied()
                    .cycle()
                    .take(n)
                    .collect()
            }
            fn sd_for(x: &[$t], k: usize) -> Vec<$t> {
                let s = SD.get(k).copied().unwrap_or_default();
                if s.len() == 1 {
                    s.to_vec()
                } else {
                    s.iter().copied().cycle().skip(1).take(x.len()).collect()
                }
            }

            fn plain(
                t: &mut String,
                f: &str,
                x: &[$t],
                n: Norm,
                nn: &str,
                ol: usize,
                inv: bool,
            ) -> core::fmt::Result {
                let mut out = vec![0.0; ol];
                let r = if inv {
                    inverse_hartley(x, n, &mut out)
                } else {
                    hartley(x, n, &mut out)
                };
                writeln!(
                    t,
                    "{}\t{}\t{nn}\t{ol}\t{}",
                    name(f),
                    list(x),
                    text(r, &out, None)
                )
            }

            fn hartley_cases(t: &mut String) -> core::fmt::Result {
                for x in SAMPLES {
                    for (n, nn) in NORMS {
                        plain(t, "hartley", x, n, nn, x.len(), false)?;
                        plain(t, "inverse_hartley", x, n, nn, x.len(), true)?;
                    }
                    for k in 0..2 {
                        let sd = sd_for(x, k);
                        let (mut out, mut so) = (vec![0.0; x.len()], vec![0.0; x.len()]);
                        let r = hartley_u(x, &sd, Norm::Backward, &mut out, &mut so);
                        writeln!(
                            t,
                            "{}\t{}\t{}\tbackward\t{}\t{}\t{}",
                            name("hartley_u"),
                            list(x),
                            list(&sd),
                            x.len(),
                            x.len(),
                            text(r, &out, Some(&so))
                        )?;
                    }
                }
                let x = SAMPLES[2];
                let bad = [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY];
                plain(t, "hartley", &[], Norm::Backward, "backward", 0, false)?;
                plain(t, "hartley", x, Norm::Backward, "backward", 3, false)?;
                plain(t, "inverse_hartley", &[], Norm::Ortho, "ortho", 0, true)?;
                plain(t, "inverse_hartley", x, Norm::Ortho, "ortho", 5, true)?;
                for b in bad {
                    plain(
                        t,
                        "hartley",
                        &[1.0, b],
                        Norm::Backward,
                        "backward",
                        2,
                        false,
                    )?;
                }
                plain(
                    t,
                    "hartley",
                    &[<$t>::MAX, <$t>::MAX],
                    Norm::Backward,
                    "backward",
                    2,
                    false,
                )?;
                plain(
                    t,
                    "hartley",
                    &[<$t>::MIN_POSITIVE],
                    Norm::Forward,
                    "forward",
                    1,
                    false,
                )?;
                plain(t, "hartley", &[-0.0], Norm::Ortho, "ortho", 1, false)?;
                for (sd, so) in [
                    (vec![-1.0], 4),
                    (vec![<$t>::NAN], 4),
                    (vec![<$t>::INFINITY], 4),
                    (vec![0.5, 0.5], 4),
                    (vec![0.5], 3),
                    (vec![<$t>::MAX], 4),
                ] {
                    let mut out = vec![0.0; 4];
                    let mut so_v = vec![0.0; so];
                    let r = hartley_u(x, &sd, Norm::Backward, &mut out, &mut so_v);
                    writeln!(
                        t,
                        "{}\t{}\t{}\tbackward\t4\t{so}\t{}",
                        name("hartley_u"),
                        list(x),
                        list(&sd),
                        text(r, &out, Some(&so_v))
                    )?;
                }
                Ok(())
            }

            fn mdct_case(
                t: &mut String,
                x: &[$t],
                w: &[$t],
                ol: usize,
                inv: bool,
            ) -> core::fmt::Result {
                let mut out = vec![0.0; ol];
                let r = if inv {
                    imdct(x, w, &mut out)
                } else {
                    mdct(x, w, &mut out)
                };
                writeln!(
                    t,
                    "{}\t{}\t{}\t{ol}\t{}",
                    name(if inv { "imdct" } else { "mdct" }),
                    list(x),
                    list(w),
                    text(r, &out, None)
                )
            }

            fn mdct_u_case(
                t: &mut String,
                x: &[$t],
                sd: &[$t],
                w: &[$t],
                ol: usize,
                so: usize,
                inv: bool,
            ) -> core::fmt::Result {
                let (mut out, mut so_v) = (vec![0.0; ol], vec![0.0; so]);
                let r = if inv {
                    imdct_u(x, sd, w, &mut out, &mut so_v)
                } else {
                    mdct_u(x, sd, w, &mut out, &mut so_v)
                };
                writeln!(
                    t,
                    "{}\t{}\t{}\t{}\t{ol}\t{so}\t{}",
                    name(if inv { "imdct_u" } else { "mdct_u" }),
                    list(x),
                    list(sd),
                    list(w),
                    text(r, &out, Some(&so_v))
                )
            }

            fn mdct_cases(t: &mut String) -> core::fmt::Result {
                for x in EVEN {
                    let w = window(x.len());
                    mdct_case(t, x, &w, x.len() / 2, false)?;
                    for k in 0..2 {
                        let sd = sd_for(x, k);
                        mdct_u_case(t, x, &sd, &w, x.len() / 2, x.len() / 2, false)?;
                    }
                }
                for x in SAMPLES {
                    let w = window(2 * x.len());
                    mdct_case(t, x, &w, 2 * x.len(), true)?;
                    for k in 0..2 {
                        let sd = sd_for(x, k);
                        mdct_u_case(t, x, &sd, &w, 2 * x.len(), 2 * x.len(), true)?;
                    }
                }
                let x = EVEN[1];
                let w = window(4);
                let bad = [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY];
                mdct_case(t, &[], &[], 0, false)?;
                mdct_case(t, &[1.0], &[1.0], 0, false)?;
                mdct_case(t, &[1.0, 2.0, 3.0], &window(3), 1, false)?;
                mdct_case(t, x, &window(2), 2, false)?;
                mdct_case(t, x, &w, 3, false)?;
                mdct_case(t, &[1.0, bad[0], 1.0, 1.0], &w, 2, false)?;
                mdct_case(t, x, &[1.0, bad[1], 1.0, 1.0], 2, false)?;
                mdct_case(t, &[<$t>::MAX; 4], &[<$t>::MAX; 4], 2, false)?;
                mdct_case(t, &[], &[], 0, true)?;
                mdct_case(t, &[1.0, 2.0], &window(3), 4, true)?;
                mdct_case(t, &[1.0, 2.0], &window(4), 3, true)?;
                mdct_case(t, &[1.0, bad[2]], &window(4), 4, true)?;
                mdct_case(t, &[1.0, 2.0], &[1.0, bad[0], 1.0, 1.0], 4, true)?;
                mdct_case(t, &[<$t>::MAX, <$t>::MAX], &window(4), 4, true)?;
                mdct_case(t, &[0.0, -0.0], &window(4), 4, true)?;
                for (sd, so) in [
                    (vec![-1.0], 2),
                    (vec![<$t>::NAN], 2),
                    (vec![0.5, 0.5], 2),
                    (vec![0.5], 1),
                ] {
                    mdct_u_case(t, x, &sd, &w, 2, so, false)?;
                }
                for (sd, so) in [
                    (vec![-1.0], 4),
                    (vec![<$t>::INFINITY], 4),
                    (vec![0.5, 0.5, 0.5], 4),
                    (vec![0.5], 3),
                ] {
                    mdct_u_case(t, &[1.0, 2.0], &sd, &window(4), 4, so, true)?;
                }
                mdct_u_case(t, &[1.0, 2.0, 3.0], &[0.5], &window(3), 1, 1, false)?;
                Ok(())
            }

            fn wht_case(
                t: &mut String,
                x: &[$t],
                o: WalshOrder,
                on: &str,
                n: Norm,
                nn: &str,
                ol: usize,
                inv: bool,
            ) -> core::fmt::Result {
                let mut out = vec![0.0; ol];
                let r = if inv {
                    inverse_walsh_hadamard(x, o, n, &mut out)
                } else {
                    walsh_hadamard(x, o, n, &mut out)
                };
                writeln!(
                    t,
                    "{}\t{}\t{on}\t{nn}\t{ol}\t{}",
                    name(if inv {
                        "inverse_walsh_hadamard"
                    } else {
                        "walsh_hadamard"
                    }),
                    list(x),
                    text(r, &out, None)
                )
            }

            #[expect(
                clippy::too_many_arguments,
                reason = "one argument for each column of a table line"
            )]
            fn wht_u_case(
                t: &mut String,
                x: &[$t],
                sd: &[$t],
                o: WalshOrder,
                on: &str,
                n: Norm,
                nn: &str,
                ol: usize,
                so: usize,
                inv: bool,
            ) -> core::fmt::Result {
                let (mut out, mut so_v) = (vec![0.0; ol], vec![0.0; so]);
                let r = if inv {
                    inverse_walsh_hadamard_u(x, sd, o, n, &mut out, &mut so_v)
                } else {
                    walsh_hadamard_u(x, sd, o, n, &mut out, &mut so_v)
                };
                writeln!(
                    t,
                    "{}\t{}\t{}\t{on}\t{nn}\t{ol}\t{so}\t{}",
                    name(if inv {
                        "inverse_walsh_hadamard_u"
                    } else {
                        "walsh_hadamard_u"
                    }),
                    list(x),
                    list(sd),
                    text(r, &out, Some(&so_v))
                )
            }

            fn wht_cases(t: &mut String) -> core::fmt::Result {
                let pow2 = [SAMPLES[0], SAMPLES[1], SAMPLES[2], SAMPLES[4]];
                for x in pow2 {
                    for (o, on) in ORDERS {
                        for (n, nn) in NORMS {
                            for inv in [false, true] {
                                wht_case(t, x, o, on, n, nn, x.len(), inv)?;
                            }
                        }
                        for k in 0..2 {
                            let sd = sd_for(x, k);
                            for inv in [false, true] {
                                wht_u_case(
                                    t,
                                    x,
                                    &sd,
                                    o,
                                    on,
                                    Norm::Ortho,
                                    "ortho",
                                    x.len(),
                                    x.len(),
                                    inv,
                                )?;
                            }
                        }
                    }
                }
                let (o, on, n, nn) = (WalshOrder::Natural, "natural", Norm::Backward, "backward");
                let x = SAMPLES[2];
                for inv in [false, true] {
                    wht_case(t, &[], o, on, n, nn, 0, inv)?;
                    wht_case(t, x, o, on, n, nn, 3, inv)?;
                    wht_case(t, SAMPLES[3], o, on, n, nn, 5, inv)?;
                    wht_case(t, &[1.0, <$t>::NAN], o, on, n, nn, 2, inv)?;
                    wht_case(t, &[1.0, <$t>::INFINITY], o, on, n, nn, 2, inv)?;
                    wht_case(t, &[<$t>::MAX, <$t>::MAX], o, on, n, nn, 2, inv)?;
                    wht_case(
                        t,
                        &[<$t>::MIN_POSITIVE, -0.0],
                        WalshOrder::Sequency,
                        "sequency",
                        n,
                        nn,
                        2,
                        inv,
                    )?;
                    for (sd, so) in [
                        (vec![-1.0], 4),
                        (vec![<$t>::NAN], 4),
                        (vec![0.5, 0.5], 4),
                        (vec![0.5], 3),
                        (vec![<$t>::MAX], 4),
                    ] {
                        wht_u_case(t, x, &sd, o, on, n, nn, 4, so, inv)?;
                    }
                    wht_u_case(t, SAMPLES[3], &[0.5], o, on, n, nn, 5, 5, inv)?;
                }
                Ok(())
            }

            pub(super) fn all(t: &mut String) -> core::fmt::Result {
                hartley_cases(t)?;
                mdct_cases(t)?;
                wht_cases(t)
            }
        }
    };
}

precision!(cases64, f64, "", 16);
precision!(cases32, f32, "_f32", 8);
