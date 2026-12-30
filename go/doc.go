// Package spectralcore finds the frequencies that are hidden in a list of
// numbers. It works for lists of any length, and it can tell you how sure
// you can be of each result. It calculates Fourier transforms, cosine and
// sine transforms, transforms over the axes of a table, and the polar form
// of a complex value with its uncertainty. Every bad input gives an error
// value, not a wrong answer. The package uses the Go standard library only
// and works with float32 and float64.
//
// Example: the frequencies of 8 samples that are 0.5 apart in time.
//
//	out := make([]float64, 8)
//	if err := spectralcore.Fftfreq(0.5, out); err != nil {
//		fmt.Println("error:", err)
//	}
//
// The functions are listed in the page docs/go.md of the repository, and
// in the README.md of the go folder.
package spectralcore
