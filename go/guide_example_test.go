package spectralcore_test

import (
	"fmt"

	spectralcore "ricemath.com/spectral-core"
)

// ExampleRfftU_guide is the example of the guide docs/guide/numbers-with-an-uncertainty.md.
func ExampleRfftU_guide() {
	x := []float64{1, 2, 3, 4}
	plain := make([]spectralcore.Complex[float64], 3)
	out := make([]spectralcore.Complex[float64], 3)
	variance := make([]spectralcore.ComplexVariance[float64], 3)
	scratch := make([]spectralcore.Complex[float64], spectralcore.FftScratchLen(4))
	if err := spectralcore.Rfft(x, spectralcore.NormBackward, plain, scratch); err != nil {
		fmt.Println("error:", err)
		return
	}
	if err := spectralcore.RfftU(x, []float64{0.5}, spectralcore.NormBackward, out, variance, scratch); err != nil {
		fmt.Println("error:", err)
		return
	}
	for k := range plain {
		fmt.Printf("plain bin %d: %g %g\n", k, plain[k].Re, plain[k].Im)
		fmt.Printf("uncertain bin %d: %g %g var %g %g %g\n", k, out[k].Re, out[k].Im,
			variance[k].Re, variance[k].Im, variance[k].Covariance)
	}

	// Output:
	// plain bin 0: 10 0
	// uncertain bin 0: 10 0 var 1 0 0
	// plain bin 1: -2 2
	// uncertain bin 1: -2 2 var 0.5 0.5 0
	// plain bin 2: -2 0
	// uncertain bin 2: -2 0 var 1 0 0
}
