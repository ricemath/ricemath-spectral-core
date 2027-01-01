// Disposable oracle body. The seven functions above come from locked libm files.
use std::collections::BTreeSet;

fn main() {
    let mut seen = BTreeSet::new();
    let mut emit = |key: String, result: String| {
        if seen.insert(key.clone()) {
            println!("{key}\t{result}");
        }
    };
    let mut kernels = vec![0.0, f64::from_bits(1), f64::MIN_POSITIVE];
    for b in [0x3e40000000000000u64, 0x3fe921fb54442d18] {
        for d in [-1i64, 0, 1] {
            kernels.push(f64::from_bits(b.wrapping_add_signed(d)));
        }
    }
    for i in 0..2048 {
        kernels.push(((f64::from(i) + 0.5) / 2048.0 - 0.5) * 1.5);
    }
    for (i, x) in kernels.into_iter().enumerate() {
        for x in [x, -x] {
            // k_sin excludes -0; its caller returns -0 directly.
            if x.to_bits() == 0x8000000000000000 {
                continue;
            }
            let y = (f64::from((i % 3) as i32) - 1.0) * f64::from_bits(0x3c30000000000000);
            let iy = (i % 2) as i32;
            emit(
                format!("k_cos\t{:016x}\t{:016x}", x.to_bits(), y.to_bits()),
                format!("{:016x}", k_cos(x, y).to_bits()),
            );
            emit(
                format!("k_sin\t{:016x}\t{:016x}\t{iy}", x.to_bits(), y.to_bits()),
                format!("{:016x}", k_sin(x, y, iy).to_bits()),
            );
            emit(
                format!("k_cosf\t{:016x}", x.to_bits()),
                format!("{:08x}", k_cosf(x).to_bits()),
            );
            emit(
                format!("k_sinf\t{:016x}", x.to_bits()),
                format!("{:08x}", k_sinf(x).to_bits()),
            );
        }
    }
    let mut inputs = vec![
        0u64,
        1,
        0x8000000000000000,
        0x0010000000000000,
        0x7fefffffffffffff,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff8000000000000,
    ];
    for h in [
        0x3fe921fb, 0x400f6a7a, 0x4002d97c, 0x401c463b, 0x4015fdbc, 0x4012d97c, 0x401921fb,
        0x413921fb, 0x3ff921fb, 0x400921fb,
    ] {
        for low in [0u64, 0xffffffff] {
            let b = (h << 32) | low;
            for d in [-1i64, 0, 1] {
                inputs.push(b.wrapping_add_signed(d));
            }
        }
    }
    for i in 0..2048u64 {
        inputs.push(
            ((1023 + i % 1024) << 52) | (i.wrapping_mul(0x9e3779b97f4a7c15) & 0xfffffffffffff),
        );
    }
    for b in inputs {
        for b in [b, b | (1 << 63)] {
            let x = f64::from_bits(b);
            // Same no-reduction entry path used by trig callers.
            let (n, a, c) = if b & 0x7fffffffffffffff <= 0x3fe921fb54442d18 {
                (0, x, 0.0)
            } else {
                rem_pio2(x)
            };
            emit(
                format!("rem_pio2\t{b:016x}"),
                format!("{n},{:016x},{:016x}", a.to_bits(), c.to_bits()),
            );
            if b >> 63 == 0 && x.is_finite() && x >= 1.0 {
                let e = ((b >> 52) as i32) - 1046;
                let mut z = f64::from_bits((b & 0xfffffffffffff) | (1046u64 << 52));
                let mut chunks = [0.0; 3];
                for c in &mut chunks[..2] {
                    *c = z as i32 as f64;
                    z = (z - *c) * 16777216.0;
                }
                chunks[2] = z;
                let mut len = 3;
                while len > 1 && chunks[len - 1] == 0.0 {
                    len -= 1;
                }
                for prec in 0..4 {
                    let mut y = [0.0; 3];
                    let n = rem_pio2_large(&chunks[..len], &mut y, e, prec);
                    emit(
                        format!(
                            "rem_pio2_large\t{:016x},{:016x},{:016x}\t{len}\t{e}\t{prec}",
                            chunks[0].to_bits(),
                            chunks[1].to_bits(),
                            chunks[2].to_bits()
                        ),
                        format!(
                            "{n},{:016x},{:016x},{:016x}",
                            y[0].to_bits(),
                            y[1].to_bits(),
                            y[2].to_bits()
                        ),
                    );
                }
            }
        }
    }
    let mut inputs = vec![
        0u32, 1, 0x80000000, 0x00800000, 0x7f7fffff, 0x7f800000, 0xff800000, 0x7fc00000,
    ];
    for b in [0x4dc90fdbu32, 0x3f490fdb] {
        for d in [-1i32, 0, 1] {
            inputs.push(b.wrapping_add_signed(d));
        }
    }
    for i in 0..2048u32 {
        inputs.push(((127 + i % 128) << 23) | (i.wrapping_mul(0x9e3779b9) & 0x7fffff));
    }
    for b in inputs {
        for b in [b, b | 0x80000000] {
            let (n, y) = rem_pio2f(f32::from_bits(b));
            emit(
                format!("rem_pio2f\t{b:08x}"),
                format!("{n},{:016x}", y.to_bits()),
            );
        }
    }
}
