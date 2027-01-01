//! Embedded DFT replay inputs. Results are always computed by the Rust library.
use core::fmt::Write as _;
use ricemath_spectral_core::{Complex, ComplexVariance, Direction, Norm, dft_direct, dft_direct_u};

pub(super) fn append(t: &mut String) -> core::fmt::Result {
    cases64(t)?;
    cases32(t)
}

fn bits64(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn list64(x: &[Complex<f64>]) -> String {
    x.iter()
        .flat_map(|v| [bits64(v.re), bits64(v.im)])
        .collect::<Vec<_>>()
        .join(",")
}
fn emit64(
    t: &mut String,
    x: &[Complex<f64>],
    sd: &[Complex<f64>],
    direction: Direction,
    norm: Norm,
    out_len: usize,
    var_len: usize,
    measured: bool,
) -> core::fmt::Result {
    let mut out = vec![Complex::ZERO; out_len];
    let mut variance = vec![ComplexVariance::ZERO; var_len];
    let result = if measured {
        dft_direct_u(x, sd, direction, norm, &mut out, &mut variance)
    } else {
        dft_direct(x, direction, norm, &mut out)
    };
    let name = if measured {
        "dft_direct_u"
    } else {
        "dft_direct"
    };
    let dir = if direction == Direction::Forward {
        "forward"
    } else {
        "inverse"
    };
    let nm = match norm {
        Norm::Backward => "backward",
        Norm::Forward => "forward",
        Norm::Ortho => "ortho",
    };
    let args = if measured {
        format!(
            "{}\t{}\t{dir}\t{nm}\t{out_len}\t{var_len}",
            list64(x),
            list64(sd)
        )
    } else {
        format!("{}\t{dir}\t{nm}\t{out_len}", list64(x))
    };
    let value = if let Err(e) = result {
        format!("error:{e}")
    } else {
        let mut text = list64(&out);
        if measured {
            text.push(';');
            text.push_str(
                &variance
                    .iter()
                    .flat_map(|v| [bits64(v.re), bits64(v.im), bits64(v.covariance)])
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        text
    };
    writeln!(t, "{name}\t{args}\t{value}")
}
fn cases64(t: &mut String) -> core::fmt::Result {
    for input in DFT_INPUTS {
        let x = parse64(input)?;
        for direction in [Direction::Forward, Direction::Inverse] {
            for norm in [Norm::Backward, Norm::Ortho, Norm::Forward] {
                emit64(t, &x, &[], direction, norm, x.len(), x.len(), false)?;
            }
        }
    }
    for input in VARIANCE_INPUTS {
        let sd = parse64(input)?;
        let x = vec![Complex::new(1.0, 0.0); sd.len()];
        for direction in [Direction::Forward, Direction::Inverse] {
            emit64(
                t,
                &x,
                &sd,
                direction,
                Norm::Backward,
                x.len(),
                x.len(),
                true,
            )?;
        }
    }
    edges64(t)
}

fn edges64(t: &mut String) -> core::fmt::Result {
    let x = [Complex::new(1.0f64, 0.0f64); 2];
    let sd = [Complex::ZERO];
    let d = Direction::Forward;
    let n = Norm::Backward;
    for measured in [false, true] {
        emit64(t, &[], &[], d, n, 0, 0, measured)?;
        emit64(t, &x, &sd, d, n, 1, 2, measured)?;
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            emit64(t, &[Complex::new(bad, 0.0); 2], &sd, d, n, 2, 2, measured)?;
        }
        emit64(
            t,
            &[Complex::new(f64::MAX, 0.0); 2],
            &sd,
            d,
            n,
            2,
            2,
            measured,
        )?;
        for v in [-0.0f64, f64::MIN_POSITIVE, f64::from_bits(1)] {
            emit64(t, &[Complex::new(v, v)], &sd, d, n, 1, 1, measured)?;
        }
    }
    variance_edges64(t)
}

fn variance_edges64(t: &mut String) -> core::fmt::Result {
    let x = [Complex::new(1.0f64, 0.0f64); 2];
    let sd = [Complex::ZERO];
    let d = Direction::Forward;
    let n = Norm::Backward;
    for v in [-1.0f64, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        emit64(t, &x, &[Complex::new(0.0, v)], d, n, 2, 2, true)?;
        emit64(t, &x, &[Complex::new(v, 0.0)], d, n, 2, 2, true)?;
    }
    emit64(t, &x, &[Complex::ZERO; 3], d, n, 2, 2, true)?;
    emit64(t, &x, &[], d, n, 2, 2, true)?;
    emit64(t, &x, &sd, d, n, 2, 1, true)?;
    emit64(t, &x, &sd, d, n, 2, 2, true)?;
    emit64(t, &x, &[Complex::new(f64::MAX, 0.0)], d, n, 2, 2, true)?;
    Ok(())
}

fn bits32(x: f32) -> String {
    format!("{:08x}", x.to_bits())
}
fn list32(x: &[Complex<f32>]) -> String {
    x.iter()
        .flat_map(|v| [bits32(v.re), bits32(v.im)])
        .collect::<Vec<_>>()
        .join(",")
}
fn emit32(
    t: &mut String,
    x: &[Complex<f32>],
    sd: &[Complex<f32>],
    direction: Direction,
    norm: Norm,
    out_len: usize,
    var_len: usize,
    measured: bool,
) -> core::fmt::Result {
    let mut out = vec![Complex::ZERO; out_len];
    let mut variance = vec![ComplexVariance::ZERO; var_len];
    let result = if measured {
        dft_direct_u(x, sd, direction, norm, &mut out, &mut variance)
    } else {
        dft_direct(x, direction, norm, &mut out)
    };
    let name = if measured {
        "dft_direct_u_f32"
    } else {
        "dft_direct_f32"
    };
    let dir = if direction == Direction::Forward {
        "forward"
    } else {
        "inverse"
    };
    let nm = match norm {
        Norm::Backward => "backward",
        Norm::Forward => "forward",
        Norm::Ortho => "ortho",
    };
    let args = if measured {
        format!(
            "{}\t{}\t{dir}\t{nm}\t{out_len}\t{var_len}",
            list32(x),
            list32(sd)
        )
    } else {
        format!("{}\t{dir}\t{nm}\t{out_len}", list32(x))
    };
    let value = if let Err(e) = result {
        format!("error:{e}")
    } else {
        let mut text = list32(&out);
        if measured {
            text.push(';');
            text.push_str(
                &variance
                    .iter()
                    .flat_map(|v| [bits32(v.re), bits32(v.im), bits32(v.covariance)])
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        text
    };
    writeln!(t, "{name}\t{args}\t{value}")
}
fn cases32(t: &mut String) -> core::fmt::Result {
    for input in DFT_INPUTS {
        let x = parse32(input)?;
        for direction in [Direction::Forward, Direction::Inverse] {
            for norm in [Norm::Backward, Norm::Ortho, Norm::Forward] {
                emit32(t, &x, &[], direction, norm, x.len(), x.len(), false)?;
            }
        }
    }
    for input in VARIANCE_INPUTS {
        let sd = parse32(input)?;
        let x = vec![Complex::new(1.0, 0.0); sd.len()];
        for direction in [Direction::Forward, Direction::Inverse] {
            emit32(
                t,
                &x,
                &sd,
                direction,
                Norm::Backward,
                x.len(),
                x.len(),
                true,
            )?;
        }
    }
    edges32(t)
}

fn edges32(t: &mut String) -> core::fmt::Result {
    let x = [Complex::new(1.0f32, 0.0f32); 2];
    let sd = [Complex::ZERO];
    let d = Direction::Forward;
    let n = Norm::Backward;
    for measured in [false, true] {
        emit32(t, &[], &[], d, n, 0, 0, measured)?;
        emit32(t, &x, &sd, d, n, 1, 2, measured)?;
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            emit32(t, &[Complex::new(bad, 0.0); 2], &sd, d, n, 2, 2, measured)?;
        }
        emit32(
            t,
            &[Complex::new(f32::MAX, 0.0); 2],
            &sd,
            d,
            n,
            2,
            2,
            measured,
        )?;
        for v in [-0.0f32, f32::MIN_POSITIVE, f32::from_bits(1)] {
            emit32(t, &[Complex::new(v, v)], &sd, d, n, 1, 1, measured)?;
        }
    }
    variance_edges32(t)
}

fn variance_edges32(t: &mut String) -> core::fmt::Result {
    let x = [Complex::new(1.0f32, 0.0f32); 2];
    let sd = [Complex::ZERO];
    let d = Direction::Forward;
    let n = Norm::Backward;
    for v in [-1.0f32, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        emit32(t, &x, &[Complex::new(0.0, v)], d, n, 2, 2, true)?;
        emit32(t, &x, &[Complex::new(v, 0.0)], d, n, 2, 2, true)?;
    }
    emit32(t, &x, &[Complex::ZERO; 3], d, n, 2, 2, true)?;
    emit32(t, &x, &[], d, n, 2, 2, true)?;
    emit32(t, &x, &sd, d, n, 2, 1, true)?;
    emit32(t, &x, &sd, d, n, 2, 2, true)?;
    emit32(t, &x, &[Complex::new(f32::MAX, 0.0)], d, n, 2, 2, true)?;
    Ok(())
}

fn parse64(s: &str) -> Result<Vec<Complex<f64>>, core::fmt::Error> {
    let parts: Vec<f64> = s
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|_| core::fmt::Error)?;
    parts
        .chunks_exact(2)
        .map(|p| {
            let &[re, im] = p else {
                return Err(core::fmt::Error);
            };
            Ok(Complex::new(re, im))
        })
        .collect()
}

fn parse32(s: &str) -> Result<Vec<Complex<f32>>, core::fmt::Error> {
    let parts: Vec<f32> = s
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|_| core::fmt::Error)?;
    parts
        .chunks_exact(2)
        .map(|p| {
            let &[re, im] = p else {
                return Err(core::fmt::Error);
            };
            Ok(Complex::new(re, im))
        })
        .collect()
}

const DFT_INPUTS: &[&str] = &[
    "-1.859375,-3.0",
    "-3.109375,-2.546875,-2.65625,1.765625",
    "-0.203125,-1.921875,1.90625,3.578125,-2.953125,-3.796875",
    "-0.234375,0.84375,-2.359375,2.328125,3.65625,-1.53125,-2.5625,-2.9375",
    "0.078125,1.734375,-3.546875,3.4375,-0.015625,-3.171875,-1.5,-2.203125,1.9375,3.5",
    "1.171875,-1.59375,2.3125,-3.234375,-2.84375,-2.5,1.84375,-3.078125,-0.578125,-3.40625,-2.625,2.9375,2.6875,-2.890625",
    "-0.375,1.921875,2.0,-1.984375,-0.921875,-3.3125,-2.640625,-1.8125,-0.046875,-0.65625,2.40625,-3.515625,3.34375,3.796875,3.25,2.234375",
    "3.578125,0.296875,1.59375,-1.71875,2.09375,-3.828125,1.984375,3.71875,0.375,3.359375,-0.359375,-3.984375,-1.6875,3.03125,1.875,-1.40625,1.421875,-0.640625,-3.0625,-0.8125,-2.8125,1.390625,2.46875,-2.609375",
    "-0.671875,-3.828125,-3.421875,-1.484375,-0.1875,-3.734375,-3.125,-1.65625,1.875,-0.171875,-2.140625,1.40625,3.453125,1.6875,0.484375,2.265625,0.203125,1.5,-0.34375,-0.703125,1.671875,1.0,-0.4375,0.875,2.71875,-0.3125,3.28125,2.703125,3.828125,-2.75",
    "1.78125,3.5,3.6875,0.546875,2.65625,-0.375,3.140625,-3.921875,2.546875,0.140625,-0.203125,-0.453125,-3.84375,0.734375,0.828125,1.359375,-1.734375,0.953125,-3.65625,-0.484375,0.046875,-3.6875,-1.546875,-3.5625,3.421875,3.296875,0.734375,-0.421875,0.953125,1.78125,0.125,2.71875",
    "2.625,0.84375,1.84375,0.625,-1.21875,0.4375,-2.25,-3.578125,-0.03125,2.140625,2.703125,0.03125,1.078125,2.421875,-1.8125,-3.015625,-1.765625,-0.859375,-1.59375,-0.640625,1.28125,-2.03125,-2.90625,0.9375,2.546875,-2.703125,3.578125,-1.734375,2.53125,1.375,-3.71875,2.921875,1.953125,-3.1875",
    "0.625,-3.53125,-0.640625,0.109375,-3.234375,2.34375,2.015625,-1.859375,-2.703125,3.375,-3.890625,-0.125,-3.59375,-2.84375,-1.453125,2.421875,1.5625,-2.921875,2.421875,-3.625,-0.03125,0.46875,2.859375,-2.484375,0.453125,-2.21875,3.90625,0.9375,-1.9375,0.9375,0.984375,0.03125,-2.71875,-1.796875,-0.109375,1.03125,-2.109375,-3.546875,2.546875,0.8125,-1.140625,-1.03125,3.546875,1.296875,3.21875,1.3125,1.390625,-2.921875,-3.6875,-2.359375,3.578125,3.765625,0.171875,3.65625,0.046875,0.078125,-1.28125,-1.046875,-1.015625,0.546875",
    "-2.546875,-3.4375,1.90625,3.0,-2.28125,3.296875,0.5,2.046875,2.765625,3.09375,-1.703125,-3.21875,-2.546875,2.609375,-2.8125,0.609375,1.765625,2.90625,1.84375,-3.46875,-0.59375,2.65625,-3.0,-3.875,-3.890625,1.765625,-2.90625,-0.40625,-3.625,1.171875,1.625,-1.453125,-3.65625,-3.796875,-0.515625,0.984375,-0.375,0.8125,-3.328125,0.515625,0.359375,-0.75,3.6875,-1.71875,-0.59375,0.25,-3.234375,3.015625,3.171875,-2.328125,-3.96875,0.265625,-0.1875,-2.59375,3.078125,-1.921875,1.453125,1.609375,-3.53125,-2.4375,-1.625,-2.984375,-1.5,-0.09375,0.609375,3.578125,-3.59375,-1.125,0.703125,-1.828125,-0.625,-2.21875,-1.359375,2.859375",
    "3.609375,-2.015625,2.453125,-3.734375,-0.75,0.296875,-0.78125,-1.65625,-2.734375,2.65625,3.03125,-0.828125,-3.609375,-2.671875,2.4375,-3.921875,-2.984375,-1.21875,-2.328125,-3.28125,0.21875,-0.5,-0.859375,-2.59375,-3.53125,3.328125,2.34375,-0.59375,0.71875,-1.8125,2.828125,1.734375,0.90625,1.8125,3.78125,-1.140625,-3.203125,-3.984375,-0.3125,3.4375,-1.4375,-0.59375,-0.5,-3.109375,0.484375,-0.53125,-0.078125,-3.53125,0.84375,-2.21875,-1.5,0.765625,-0.4375,-0.21875,-0.125,-1.625,0.125,2.78125,3.109375,0.796875,1.953125,-1.28125,0.375,-1.515625,-1.140625,0.765625,-3.296875,-1.96875,-3.15625,-2.234375,-2.09375,-3.109375,-1.296875,1.328125,0.0,2.765625,3.5625,-3.296875,3.875,1.078125,-3.40625,-3.15625,1.0,-1.734375,-2.265625,1.25,0.90625,-1.953125,2.25,2.1875,1.96875,-1.828125,1.203125,2.671875,-3.875,-3.859375,0.953125,-1.265625,2.109375,-1.03125,-0.328125,3.609375,0.453125,3.15625,-2.6875,1.0625,0.75,0.078125,-3.609375,2.796875,1.78125,-2.328125,-2.03125,3.515625,1.75,3.796875,-2.46875,-3.28125,-2.5625,-3.65625,4.0,-2.03125,2.515625,2.03125,-2.171875,2.140625,-1.421875,-1.5625",
];

const VARIANCE_INPUTS: &[&str] = &[
    "0.890625,1.734375",
    "1.640625,1.71875,1.296875,1.09375",
    "1.578125,2.265625,3.96875,0.984375,1.34375,0.671875,1.390625,1.5625,1.359375,1.640625",
    "1.921875,2.65625,2.15625,0.421875,2.046875,0.875,2.71875,0.78125,0.578125,1.125,0.78125,1.078125,0.953125,2.21875,0.96875,2.65625",
    "0.46875,0.34375,3.34375,3.1875,3.078125,2.390625,0.359375,3.953125,0.765625,2.75,0.234375,3.203125,0.390625,2.84375,1.328125,0.921875,1.0625,2.953125",
];
