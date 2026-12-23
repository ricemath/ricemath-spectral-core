package com.ricemath.spectralcore;

import com.ricemath.spectralcore.SpectralCore.Direction;
import com.ricemath.spectralcore.SpectralCore.Kind;
import com.ricemath.spectralcore.SpectralCore.Norm;
import com.ricemath.spectralcore.SpectralCore.Order;

/** The Hartley, Walsh-Hadamard, MDCT, N-d real and type V to VIII transforms, checked by identities. Argument: none. */
public final class NewTransformsTest {
    private static final double[] X = {1.0, -2.0, 0.5, 4.0, 3.0, -1.0, 2.0, 0.25};

    private NewTransformsTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    private static void near(double[] got, double[] want, double eps, String what) {
        check(got.length == want.length, what + ": length " + got.length + " != " + want.length);
        for (int i = 0; i < got.length; i++) {
            check(Math.abs(got[i] - want[i]) <= eps, what + " at " + i + ": " + got[i] + " != " + want[i]);
        }
    }

    private static void fails(Runnable r, SpectralException.Kind kind, String what) {
        try {
            r.run();
        } catch (SpectralException e) {
            check(e.kind() == kind, what + ": wrong kind " + e.getMessage());
            return;
        }
        throw new AssertionError(what + ": no error");
    }

    private static void hartley() {
        double[] f = new double[2 * X.length];
        for (int i = 0; i < X.length; i++) {
            f[2 * i] = X[i];
        }
        double[] spec = SpectralCore.fft(f, Direction.FORWARD, Norm.BACKWARD);
        double[] want = new double[X.length];
        for (int i = 0; i < X.length; i++) {
            want[i] = spec[2 * i] - spec[2 * i + 1];
        }
        double[] h = SpectralCore.hartley(X, Norm.BACKWARD);
        near(h, want, 1e-12, "hartley against fft");
        near(SpectralCore.inverseHartley(h, Norm.BACKWARD), X, 1e-12, "hartley round trip");
        SpectralCore.RealU u = SpectralCore.hartleyU(X, new double[] {0.1}, Norm.BACKWARD);
        near(u.value(), h, 0.0, "hartleyU value");
        for (double s : u.stdDev()) {
            check(s > 0.0, "hartleyU std dev");
        }
        float[] hf = SpectralCore.hartley(new float[] {1f, 2f, 3f, 4f}, Norm.BACKWARD);
        check(Math.abs(hf[0] - 10f) < 1e-5, "hartley float");
    }

    private static void walsh() {
        near(SpectralCore.walshHadamard(new double[] {1, 0, 0, 0}, Order.NATURAL, Norm.BACKWARD),
            new double[] {1, 1, 1, 1}, 1e-14, "walsh impulse");
        for (Order o : Order.values()) {
            double[] w = SpectralCore.walshHadamard(X, o, Norm.ORTHO);
            near(SpectralCore.inverseWalshHadamard(w, o, Norm.ORTHO), X, 1e-12, "walsh round trip " + o);
        }
        float[] wf = SpectralCore.walshHadamard(new float[] {1f, 0f}, Order.SEQUENCY, Norm.BACKWARD);
        check(wf[0] == 1f && wf[1] == 1f, "walsh float");
        fails(() -> SpectralCore.walshHadamard(new double[3], Order.NATURAL, Norm.BACKWARD),
            SpectralException.Kind.INVALID_INPUT, "walsh length 3");
    }

    private static void typesFiveToEight() {
        for (Kind k : new Kind[] {Kind.DCT5, Kind.DCT6, Kind.DCT7, Kind.DCT8, Kind.DST5, Kind.DST6, Kind.DST7,
            Kind.DST8}) {
            double[] t = SpectralCore.realTransform(X, k, Norm.BACKWARD);
            near(SpectralCore.inverseRealTransform(t, k, Norm.BACKWARD), X, 1e-10, "round trip " + k);
        }
    }

    private static void mdct() {
        double[] win = new double[8];
        for (int i = 0; i < 8; i++) {
            win[i] = Math.sin(Math.PI * (i + 0.5) / 8.0);
        }
        double[] m = SpectralCore.mdct(X, win);
        check(m.length == 4, "mdct length");
        check(SpectralCore.imdct(m, win).length == 8, "imdct length");
        fails(() -> SpectralCore.mdct(X, new double[4]), SpectralException.Kind.LENGTH, "mdct window length");
    }

    private static void nd() {
        double[] x = {1, 2, 3, 4, 5, 6, 7, 8};
        int[] shape = {2, 4};
        int[] axes = {0, 1};
        double[] half = SpectralCore.rfftn(x, shape, axes, Norm.BACKWARD);
        check(half.length == 12, "rfftn length");
        double[] c = new double[16];
        for (int i = 0; i < 8; i++) {
            c[2 * i] = x[i];
        }
        double[] full = SpectralCore.fftn(c, shape, axes, Direction.FORWARD, Norm.BACKWARD);
        for (int row = 0; row < 2; row++) {
            for (int col = 0; col < 3; col++) {
                for (int part = 0; part < 2; part++) {
                    check(Math.abs(half[2 * (row * 3 + col) + part] - full[2 * (row * 4 + col) + part]) < 1e-12,
                        "rfftn against fftn");
                }
            }
        }
        near(SpectralCore.irfftn(half, shape, axes, Norm.BACKWARD), x, 1e-12, "irfftn round trip");
        SpectralCore.ComplexU u = SpectralCore.rfftnU(x, new double[] {0.5}, shape, axes, Norm.BACKWARD);
        check(u.value().length == 12 && u.variance().length == 18, "rfftnU lengths");
        SpectralCore.RealU r = SpectralCore.irfftnU(half, new double[] {0.5, 0.0}, shape, axes, Norm.BACKWARD);
        check(r.value().length == 8 && r.stdDev().length == 8, "irfftnU lengths");
        near(SpectralCore.rfftn(new double[] {1, 2, 3, 4}, new int[] {2, 2}, axes, Norm.BACKWARD),
            new double[] {10, 0, -2, 0, -4, 0, 0, 0}, 1e-12, "rfftn example");
        near(SpectralCore.hartley(new double[] {1, 0, 0, 0}, Norm.BACKWARD), new double[] {1, 1, 1, 1}, 1e-14,
            "hartley example");
        float[] hf = SpectralCore.rfftn(new float[] {1f, 2f, 3f, 4f}, new int[] {4}, new int[] {0}, Norm.BACKWARD);
        check(hf.length == 6 && Math.abs(hf[0] - 10f) < 1e-5, "rfftn float");
        fails(() -> SpectralCore.rfftn(x, new int[] {3, 3}, axes, Norm.BACKWARD), SpectralException.Kind.LENGTH,
            "rfftn shape mismatch");
        fails(() -> SpectralCore.rfftn(x, shape, new int[] {5}, Norm.BACKWARD), SpectralException.Kind.INVALID_INPUT,
            "rfftn axis");
        fails(() -> SpectralCore.hartleyU(X, new double[] {-1.0}, Norm.BACKWARD), SpectralException.Kind.INVALID_INPUT,
            "hartleyU negative std dev");
    }

    /**
     * Run the tests.
     *
     * @param args none
     */
    public static void main(String[] args) {
        hartley();
        walsh();
        typesFiveToEight();
        mdct();
        nd();
        System.out.println("NewTransformsTest ok");
    }
}
