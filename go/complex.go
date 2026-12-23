package spectralcore

// Complex is a complex number: two floats, the real part first.
type Complex[T Float] struct {
	// Re is the real part.
	Re T
	// Im is the imaginary part.
	Im T
}

// NewComplex gives the number re + i im. It has no error.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{Re: re, Im: im} }

// Add gives a + b: (a.Re + b.Re) + i (a.Im + b.Im). It has no error.
func (a Complex[T]) Add(b Complex[T]) Complex[T] {
	return NewComplex(a.Re+b.Re, a.Im+b.Im)
}

// Sub gives a - b: (a.Re - b.Re) + i (a.Im - b.Im). It has no error.
func (a Complex[T]) Sub(b Complex[T]) Complex[T] {
	return NewComplex(a.Re-b.Re, a.Im-b.Im)
}

// Mul gives a * b: (a.Re b.Re - a.Im b.Im) + i (a.Re b.Im + a.Im b.Re).
// Each product is rounded before the sum, as in the Rust. It has no error.
func (a Complex[T]) Mul(b Complex[T]) Complex[T] {
	return NewComplex(
		T(a.Re*b.Re)-T(a.Im*b.Im),
		T(a.Re*b.Im)+T(a.Im*b.Re),
	)
}
