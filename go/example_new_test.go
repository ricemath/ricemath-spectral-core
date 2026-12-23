package spectralcore_test

// Examples of the new transforms. docs/go.md holds the same code and output;
// TestDocsGoNewExamples checks that.

import (
	"fmt"

	spectralcore "github.com/ricemath/ricemath-spectral-core/go"
)

// ExampleRfftnScratchLen shows the scratch length of Rfftn for a 2 by 4 array.
func ExampleRfftnScratchLen() {
	// docs:start
	fmt.Println(spectralcore.RfftnScratchLen([]int{2, 4}, []int{0, 1}))
	// docs:end

	// Output:
	// 16
}

// ExampleIrfftnScratchLen shows the scratch length of Irfftn for a 2 by 4 array.
func ExampleIrfftnScratchLen() {
	// docs:start
	fmt.Println(spectralcore.IrfftnScratchLen([]int{2, 4}, []int{0, 1}))
	// docs:end

	// Output:
	// 22
}

// ExampleRfftn finds the half spectrum of a 2 by 4 array.
func ExampleRfftn() {
	// docs:start
	x := []float64{1, 2, 3, 4, 5, 6, 7, 8}
	shape, axes := []int{2, 4}, []int{0, 1}
	out := make([]spectralcore.Complex[float64], 6)
	scratch := make([]spectralcore.Complex[float64], spectralcore.RfftnScratchLen(shape, axes))
	err := spectralcore.Rfftn(x, shape, axes, spectralcore.NormBackward, out, scratch)
	for _, v := range out {
		fmt.Printf("%.4f%+.4fi\n", v.Re, v.Im)
	}
	fmt.Println(err)
	// docs:end

	// Output:
	// 36.0000+0.0000i
	// -4.0000+4.0000i
	// -4.0000+0.0000i
	// -16.0000+0.0000i
	// 0.0000+0.0000i
	// 0.0000+0.0000i
	// <nil>
}

// ExampleRfftnU finds the half spectrum of a 2 by 4 array and its variance.
func ExampleRfftnU() {
	// docs:start
	x := []float64{1, 2, 3, 4, 5, 6, 7, 8}
	shape, axes := []int{2, 4}, []int{0, 1}
	out := make([]spectralcore.Complex[float64], 6)
	variance := make([]spectralcore.ComplexVariance[float64], 6)
	scratch := make([]spectralcore.Complex[float64], spectralcore.RfftnScratchLen(shape, axes))
	err := spectralcore.RfftnU(x, []float64{0.5}, shape, axes, spectralcore.NormBackward, out, variance, scratch)
	fmt.Printf("%.4f %.4f %.4f\n", variance[0].Re, variance[0].Im, variance[1].Re)
	fmt.Println(err)
	// docs:end

	// Output:
	// 2.0000 0.0000 1.0000
	// <nil>
}

// ExampleIrfftn goes back from the half spectrum of a 2 by 4 array.
func ExampleIrfftn() {
	// docs:start
	x := []float64{1, 2, 3, 4, 5, 6, 7, 8}
	shape, axes := []int{2, 4}, []int{0, 1}
	half := make([]spectralcore.Complex[float64], 6)
	back := make([]float64, 8)
	scratch := make([]spectralcore.Complex[float64], spectralcore.IrfftnScratchLen(shape, axes))
	_ = spectralcore.Rfftn(x, shape, axes, spectralcore.NormBackward, half, scratch)
	err := spectralcore.Irfftn(half, shape, axes, spectralcore.NormBackward, back, scratch)
	fmt.Printf("%.4f\n", back)
	fmt.Println(err)
	// docs:end

	// Output:
	// [1.0000 2.0000 3.0000 4.0000 5.0000 6.0000 7.0000 8.0000]
	// <nil>
}

// ExampleIrfftnU goes back from the half spectrum and gives the uncertainty of each sample.
func ExampleIrfftnU() {
	// docs:start
	x := []float64{1, 2, 3, 4, 5, 6, 7, 8}
	shape, axes := []int{2, 4}, []int{0, 1}
	half := make([]spectralcore.Complex[float64], 6)
	back, backStd := make([]float64, 8), make([]float64, 8)
	scratch := make([]spectralcore.Complex[float64], spectralcore.IrfftnScratchLen(shape, axes))
	_ = spectralcore.Rfftn(x, shape, axes, spectralcore.NormBackward, half, scratch)
	std := []spectralcore.Complex[float64]{spectralcore.NewComplex(0.5, 0.5)}
	err := spectralcore.IrfftnU(half, std, shape, axes, spectralcore.NormBackward, back, backStd, scratch)
	fmt.Printf("%.4f\n", backStd)
	fmt.Println(err)
	// docs:end

	// Output:
	// [0.2165 0.2165 0.2165 0.2165 0.2165 0.2165 0.2165 0.2165]
	// <nil>
}

// ExampleRealTransform_dct5 computes a cosine transform of type V.
func ExampleRealTransform_dct5() {
	// docs:start
	x := []float64{1, 2, 3, 4}
	out := make([]float64, 4)
	err := spectralcore.RealTransform(x, spectralcore.RealKindDct5, spectralcore.NormBackward, out, nil)
	fmt.Printf("%.4f\n", out)
	fmt.Println(err)
	// docs:end

	// Output:
	// [10.0000 -2.0245 0.3460 0.1784]
	// <nil>
}

// ExampleHartley computes the Hartley transform of four samples.
func ExampleHartley() {
	// docs:start
	out := make([]float64, 4)
	err := spectralcore.Hartley([]float64{1, 2, 3, 4}, spectralcore.NormBackward, out)
	fmt.Printf("%.4f\n", out)
	fmt.Println(err)
	// docs:end

	// Output:
	// [10.0000 -4.0000 -2.0000 0.0000]
	// <nil>
}

// ExampleInverseHartley goes back from the Hartley transform.
func ExampleInverseHartley() {
	// docs:start
	x := []float64{1, 2, 3, 4}
	h, back := make([]float64, 4), make([]float64, 4)
	_ = spectralcore.Hartley(x, spectralcore.NormBackward, h)
	err := spectralcore.InverseHartley(h, spectralcore.NormBackward, back)
	fmt.Printf("%.4f\n", back)
	fmt.Println(err)
	// docs:end

	// Output:
	// [1.0000 2.0000 3.0000 4.0000]
	// <nil>
}

// ExampleHartleyU computes the Hartley transform and the uncertainty of each coefficient.
func ExampleHartleyU() {
	// docs:start
	out, std := make([]float64, 4), make([]float64, 4)
	err := spectralcore.HartleyU([]float64{1, 2, 3, 4}, []float64{0.5}, spectralcore.NormBackward, out, std)
	fmt.Printf("%.4f\n", std)
	fmt.Println(err)
	// docs:end

	// Output:
	// [1.0000 1.0000 1.0000 1.0000]
	// <nil>
}

// ExampleMdct computes the MDCT of a block of four samples with a sine window.
func ExampleMdct() {
	// docs:start
	x := []float64{1, 2, 3, 4}
	window := []float64{0.3826834324, 0.9238795325, 0.9238795325, 0.3826834324}
	out := make([]float64, 2)
	err := spectralcore.Mdct(x, window, out)
	fmt.Printf("%.4f\n", out)
	fmt.Println(err)
	// docs:end

	// Output:
	// [-4.5355 -0.2929]
	// <nil>
}

// ExampleImdct turns two coefficients into a block of four samples.
func ExampleImdct() {
	// docs:start
	window := []float64{0.3826834324, 0.9238795325, 0.9238795325, 0.3826834324}
	out := make([]float64, 4)
	err := spectralcore.Imdct([]float64{1, -1}, window, out)
	fmt.Printf("%.4f\n", out)
	fmt.Println(err)
	// docs:end

	// Output:
	// [0.5000 -1.2071 -0.5000 -0.2071]
	// <nil>
}

// ExampleWalshHadamard computes the Walsh-Hadamard transform of four samples.
func ExampleWalshHadamard() {
	// docs:start
	out := make([]float64, 4)
	err := spectralcore.WalshHadamard([]float64{1, 2, 3, 4}, spectralcore.WalshNatural, spectralcore.NormBackward, out)
	fmt.Println(out, err)
	// docs:end

	// Output:
	// [10 -2 -4 0] <nil>
}

// ExampleInverseWalshHadamard goes back from the Walsh-Hadamard transform in sequency order.
func ExampleInverseWalshHadamard() {
	// docs:start
	x := []float64{1, 2, 3, 4}
	w, back := make([]float64, 4), make([]float64, 4)
	_ = spectralcore.WalshHadamard(x, spectralcore.WalshSequency, spectralcore.NormBackward, w)
	err := spectralcore.InverseWalshHadamard(w, spectralcore.WalshSequency, spectralcore.NormBackward, back)
	fmt.Println(w, back, err)
	// docs:end

	// Output:
	// [10 -4 0 -2] [1 2 3 4] <nil>
}
