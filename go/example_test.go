package spectralcore_test

import (
	"errors"
	"fmt"

	spectralcore "github.com/ricemath/ricemath-spectral-core/go"
)

// ExampleNewPolar turns the value 3+4i and its variance into an amplitude and a phase.
func ExampleNewPolar() {
	// docs:start
	value := spectralcore.NewComplex(3.0, 4.0)
	variance := spectralcore.ComplexVariance[float64]{Re: 0.25, Im: 0.25, Covariance: 0}
	polar, err := spectralcore.NewPolar(value, variance)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("amplitude %.10g +- %.10g\n", polar.Amplitude, polar.AmplitudeStdDev)
	fmt.Printf("phase %.10g +- %.10g\n", polar.Phase, polar.PhaseStdDev)
	// docs:end

	// Output:
	// amplitude 5 +- 0.5
	// phase 0.927295218 +- 0.1
}

// ExampleFftScratchLen shows the scratch length of a transform of 8 samples.
func ExampleFftScratchLen() {
	fmt.Printf("scratch for 8 samples: %d\n", spectralcore.FftScratchLen(8))
	// Output:
	// scratch for 8 samples: 16
}

// ExampleRealScratchLen shows the scratch length of a cosine transform of type II.
func ExampleRealScratchLen() {
	n := spectralcore.RealScratchLen(8, spectralcore.RealKindDct2)
	fmt.Printf("scratch for 8 samples: %d\n", n)
	// Output:
	// scratch for 8 samples: 64
}

// Example_errors shows a refused input, checked with errors.Is and read with errors.As.
func Example_errors() {
	// docs:start
	zero := spectralcore.NewComplex(0.0, 0.0)
	variance := spectralcore.ComplexVariance[float64]{Re: 0.25, Im: 0.25, Covariance: 0}
	_, err := spectralcore.NewPolar(zero, variance)
	fmt.Println("is invalid input:", errors.Is(err, spectralcore.ErrInvalidInput))
	var bad *spectralcore.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("name %q, reason %q\n", bad.Name, bad.Reason)
	}
	fmt.Println("text:", err)
	// docs:end

	// Output:
	// is invalid input: true
	// name "value", reason "is zero within its uncertainty"
	// text: value: is zero within its uncertainty
}
