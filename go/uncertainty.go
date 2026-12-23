package spectralcore

// ComplexVariance holds the variances of the two parts of a complex value
// and their covariance. The unit is the square of the unit of the value.
type ComplexVariance[T Float] struct {
	// Re is the variance of the real part.
	Re T
	// Im is the variance of the imaginary part.
	Im T
	// Covariance is the covariance of the real and the imaginary part.
	Covariance T
}

// Polar holds an amplitude and a phase with their standard uncertainties.
type Polar[T Float] struct {
	// Amplitude is the absolute value.
	Amplitude T
	// AmplitudeStdDev is the standard uncertainty of Amplitude.
	AmplitudeStdDev T
	// Phase is the angle in radians, from -pi to pi.
	Phase T
	// PhaseStdDev is the standard uncertainty of Phase in radians.
	PhaseStdDev T
}

// NewPolar turns a complex result and its variance into an amplitude and a
// phase, each with a standard uncertainty, by the first derivative.
// Amplitude = hypot(re, im); Phase = atan2(im, re) in radians; the
// uncertainties are in the unit of the value and in radians.
//
// It returns an *InvalidInputError (ErrInvalidInput) when value or variance
// is not finite, when a variance is negative, and when value is zero within
// its uncertainty: its squared amplitude is not above the largest variance in
// any direction.
func NewPolar[T Float](value Complex[T], variance ComplexVariance[T]) (Polar[T], error) {
	if !(isFinite(value.Re) && isFinite(value.Im)) {
		return Polar[T]{}, &InvalidInputError{Name: "value", Reason: "must be finite"}
	}
	re, im, covariance := variance.Re, variance.Im, variance.Covariance
	good := isFinite(re) && re >= 0 && isFinite(im) && im >= 0 && isFinite(covariance)
	if !good {
		return Polar[T]{}, &InvalidInputError{Name: "variance", Reason: "must be finite and not negative"}
	}
	half := fromF64[T](0.5)
	largest := T((re+im)*half) + hypot(T((re-im)*half), covariance)
	amplitude := hypot(value.Re, value.Im)
	if T(amplitude*amplitude) <= largest {
		return Polar[T]{}, &InvalidInputError{Name: "value", Reason: "is zero within its uncertainty"}
	}
	c, s := value.Re/amplitude, value.Im/amplitude
	cross := T(T(c*s)*covariance) * fromF64[T](2.0)
	cc, ss := T(c*c), T(s*s)
	along := T(T(cc*re)+T(ss*im)) + cross
	across := T(T(ss*re)+T(cc*im)) - cross
	return Polar[T]{
		Amplitude:       amplitude,
		AmplitudeStdDev: rootOrZero(along),
		Phase:           atan2(value.Im, value.Re),
		PhaseStdDev:     rootOrZero(across) / amplitude,
	}, nil
}

// rootOrZero is the square root of v when v is above 0, else 0.
func rootOrZero[T Float](v T) T {
	if v > 0 {
		return sqrt(v)
	}
	return 0
}
