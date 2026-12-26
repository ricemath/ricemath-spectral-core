//go:build cgo

package spectralcorecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_spectral_core_capi.a -ldl -lpthread -lm
#include "ricemath_spectral_core.h"
*/
import "C"

import (
	"fmt"
	"math"
	"unsafe"

	spectralcore "ricemath.com/spectral-core"
)

// The status codes of the C library.
const (
	statusInvalidInput = C.RM_SPECTRALCORE_INVALID_INPUT
	statusLength       = C.RM_SPECTRALCORE_LENGTH
	statusOverflow     = C.RM_SPECTRALCORE_OVERFLOW
	statusNullPointer  = C.RM_SPECTRALCORE_NULL_POINTER
)

// ptr gives the address of the first item of a slice, or nil for an empty slice
// (the C library accepts a null pointer only with length 0).
func ptr[S any](s []S) unsafe.Pointer {
	if len(s) == 0 {
		return nil
	}
	return unsafe.Pointer(&s[0])
}

// sizes copies a list of ints to a list of size_t.
func sizes(s []int) []C.size_t {
	out := make([]C.size_t, len(s))
	for i, v := range s {
		out[i] = C.size_t(v)
	}
	return out
}

// axisCodes gives the item codes of a kinds list: 0 none, 1 forward, 2 inverse, 3 plus a real kind.
func axisCodes(s []spectralcore.AxisKind) []C.int32_t {
	out := make([]C.int32_t, len(s))
	for i, k := range s {
		switch k.Kind {
		case spectralcore.AxisKindNone:
			out[i] = 0
		case spectralcore.AxisKindFourier:
			out[i] = 1 + C.int32_t(k.Direction)
		case spectralcore.AxisKindReal:
			out[i] = 3 + C.int32_t(k.Real)
		}
	}
	return out
}

// check maps a status and its detail record to the errors of package spectralcore.
func check(status C.int32_t, d *C.rm_spectralcore_detail) error {
	if status == C.RM_SPECTRALCORE_OK {
		return nil
	}
	name := C.GoString(&d.argument[0])
	reason := C.GoString(&d.reason[0])
	switch status {
	case statusInvalidInput:
		return &spectralcore.InvalidInputError{Name: name, Reason: reason}
	case statusLength:
		e := &spectralcore.LengthError{Name: name}
		if _, err := fmt.Sscanf(reason, "length %d, expected %d", &e.Found, &e.Expected); err != nil {
			e.Found, e.Expected = -1, -1
		}
		return e
	case statusOverflow:
		return &spectralcore.OverflowError{Function: name}
	case statusNullPointer:
		return fmt.Errorf("RM_SPECTRALCORE_NULL_POINTER: %s: %s", name, reason)
	default:
		return fmt.Errorf("RM_SPECTRALCORE status %d: %s: %s", int(status), name, reason)
	}
}

// DftDirect is the Rust function dft_direct for float64, called through rm_spectralcore_dft_direct.
func DftDirect(x []spectralcore.Complex[float64], direction spectralcore.Direction, norm spectralcore.Norm, out []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_dft_direct((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// DftDirectF32 is the Rust function dft_direct for float32, called through rm_spectralcore_dft_direct_f32.
func DftDirectF32(x []spectralcore.Complex[float32], direction spectralcore.Direction, norm spectralcore.Norm, out []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_dft_direct_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// DftDirectU is the Rust function dft_direct_u for float64, called through rm_spectralcore_dft_direct_u.
func DftDirectU(x, stdDev []spectralcore.Complex[float64], direction spectralcore.Direction, norm spectralcore.Norm, out []spectralcore.Complex[float64], variance []spectralcore.ComplexVariance[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_dft_direct_u((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c64)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance64)(ptr(variance)), C.size_t(len(variance)), &d), &d)
}

// DftDirectUF32 is the Rust function dft_direct_u for float32, called through rm_spectralcore_dft_direct_u_f32.
func DftDirectUF32(x, stdDev []spectralcore.Complex[float32], direction spectralcore.Direction, norm spectralcore.Norm, out []spectralcore.Complex[float32], variance []spectralcore.ComplexVariance[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_dft_direct_u_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c32)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance32)(ptr(variance)), C.size_t(len(variance)), &d), &d)
}

// Fft is the Rust function fft for float64, called through rm_spectralcore_fft.
func Fft(x []spectralcore.Complex[float64], direction spectralcore.Direction, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_fft((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// FftF32 is the Rust function fft for float32, called through rm_spectralcore_fft_f32.
func FftF32(x []spectralcore.Complex[float32], direction spectralcore.Direction, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_fft_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// FftU is the Rust function fft_u for float64, called through rm_spectralcore_fft_u.
func FftU(x, stdDev []spectralcore.Complex[float64], direction spectralcore.Direction, norm spectralcore.Norm, out []spectralcore.Complex[float64], variance []spectralcore.ComplexVariance[float64], scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_fft_u((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c64)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance64)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// FftUF32 is the Rust function fft_u for float32, called through rm_spectralcore_fft_u_f32.
func FftUF32(x, stdDev []spectralcore.Complex[float32], direction spectralcore.Direction, norm spectralcore.Norm, out []spectralcore.Complex[float32], variance []spectralcore.ComplexVariance[float32], scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_fft_u_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c32)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance32)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// Rfft is the Rust function rfft for float64, called through rm_spectralcore_rfft.
func Rfft(x []float64, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_rfft((*C.double)(ptr(x)), C.size_t(len(x)), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// RfftF32 is the Rust function rfft for float32, called through rm_spectralcore_rfft_f32.
func RfftF32(x []float32, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_rfft_f32((*C.float)(ptr(x)), C.size_t(len(x)), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// RfftU is the Rust function rfft_u for float64, called through rm_spectralcore_rfft_u.
func RfftU(x, stdDev []float64, norm spectralcore.Norm, out []spectralcore.Complex[float64], variance []spectralcore.ComplexVariance[float64], scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_rfft_u((*C.double)(ptr(x)), C.size_t(len(x)), (*C.double)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance64)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// RfftUF32 is the Rust function rfft_u for float32, called through rm_spectralcore_rfft_u_f32.
func RfftUF32(x, stdDev []float32, norm spectralcore.Norm, out []spectralcore.Complex[float32], variance []spectralcore.ComplexVariance[float32], scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_rfft_u_f32((*C.float)(ptr(x)), C.size_t(len(x)), (*C.float)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance32)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// Irfft is the Rust function irfft for float64, called through rm_spectralcore_irfft.
func Irfft(x []spectralcore.Complex[float64], norm spectralcore.Norm, out []float64, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_irfft((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// IrfftF32 is the Rust function irfft for float32, called through rm_spectralcore_irfft_f32.
func IrfftF32(x []spectralcore.Complex[float32], norm spectralcore.Norm, out []float32, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_irfft_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// IrfftU is the Rust function irfft_u for float64, called through rm_spectralcore_irfft_u.
func IrfftU(x, stdDev []spectralcore.Complex[float64], norm spectralcore.Norm, out, outStdDev []float64, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_irfft_u((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c64)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), (*C.double)(ptr(outStdDev)), C.size_t(len(outStdDev)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// IrfftUF32 is the Rust function irfft_u for float32, called through rm_spectralcore_irfft_u_f32.
func IrfftUF32(x, stdDev []spectralcore.Complex[float32], norm spectralcore.Norm, out, outStdDev []float32, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_irfft_u_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c32)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), (*C.float)(ptr(outStdDev)), C.size_t(len(outStdDev)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// RealTransform is the Rust function real_transform for float64, called through rm_spectralcore_real_transform.
func RealTransform(x []float64, kind spectralcore.RealKind, norm spectralcore.Norm, out []float64, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_real_transform((*C.double)(ptr(x)), C.size_t(len(x)), C.int32_t(kind), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// RealTransformF32 is the Rust function real_transform for float32, called through rm_spectralcore_real_transform_f32.
func RealTransformF32(x []float32, kind spectralcore.RealKind, norm spectralcore.Norm, out []float32, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_real_transform_f32((*C.float)(ptr(x)), C.size_t(len(x)), C.int32_t(kind), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// InverseRealTransform is the Rust function inverse_real_transform for float64, called through rm_spectralcore_inverse_real_transform.
func InverseRealTransform(x []float64, kind spectralcore.RealKind, norm spectralcore.Norm, out []float64, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_inverse_real_transform((*C.double)(ptr(x)), C.size_t(len(x)), C.int32_t(kind), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// InverseRealTransformF32 is the Rust function inverse_real_transform for float32, called through rm_spectralcore_inverse_real_transform_f32.
func InverseRealTransformF32(x []float32, kind spectralcore.RealKind, norm spectralcore.Norm, out []float32, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_inverse_real_transform_f32((*C.float)(ptr(x)), C.size_t(len(x)), C.int32_t(kind), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// RealTransformU is the Rust function real_transform_u for float64, called through rm_spectralcore_real_transform_u.
func RealTransformU(x, stdDev []float64, kind spectralcore.RealKind, norm spectralcore.Norm, out, outStdDev []float64, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_real_transform_u((*C.double)(ptr(x)), C.size_t(len(x)), (*C.double)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(kind), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), (*C.double)(ptr(outStdDev)), C.size_t(len(outStdDev)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// RealTransformUF32 is the Rust function real_transform_u for float32, called through rm_spectralcore_real_transform_u_f32.
func RealTransformUF32(x, stdDev []float32, kind spectralcore.RealKind, norm spectralcore.Norm, out, outStdDev []float32, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_real_transform_u_f32((*C.float)(ptr(x)), C.size_t(len(x)), (*C.float)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(kind), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), (*C.float)(ptr(outStdDev)), C.size_t(len(outStdDev)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// Fftn is the Rust function fftn for float64, called through rm_spectralcore_fftn.
func Fftn(x []spectralcore.Complex[float64], shape, axes []int, direction spectralcore.Direction, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_fftn((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// FftnF32 is the Rust function fftn for float32, called through rm_spectralcore_fftn_f32.
func FftnF32(x []spectralcore.Complex[float32], shape, axes []int, direction spectralcore.Direction, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_fftn_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// FftnU is the Rust function fftn_u for float64, called through rm_spectralcore_fftn_u.
func FftnU(x, stdDev []spectralcore.Complex[float64], shape, axes []int, direction spectralcore.Direction, norm spectralcore.Norm, out []spectralcore.Complex[float64], variance []spectralcore.ComplexVariance[float64], scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_fftn_u((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c64)(ptr(stdDev)), C.size_t(len(stdDev)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance64)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// FftnUF32 is the Rust function fftn_u for float32, called through rm_spectralcore_fftn_u_f32.
func FftnUF32(x, stdDev []spectralcore.Complex[float32], shape, axes []int, direction spectralcore.Direction, norm spectralcore.Norm, out []spectralcore.Complex[float32], variance []spectralcore.ComplexVariance[float32], scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_fftn_u_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c32)(ptr(stdDev)), C.size_t(len(stdDev)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance32)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// Fftfreq is the Rust function fftfreq for float64, called through rm_spectralcore_fftfreq.
func Fftfreq(spacing float64, out []float64) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_fftfreq(C.double(spacing), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// FftfreqF32 is the Rust function fftfreq for float32, called through rm_spectralcore_fftfreq_f32.
func FftfreqF32(spacing float32, out []float32) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_fftfreq_f32(C.float(spacing), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// Rfftfreq is the Rust function rfftfreq for float64, called through rm_spectralcore_rfftfreq.
func Rfftfreq(n int, spacing float64, out []float64) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_rfftfreq(C.size_t(n), C.double(spacing), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// RfftfreqF32 is the Rust function rfftfreq for float32, called through rm_spectralcore_rfftfreq_f32.
func RfftfreqF32(n int, spacing float32, out []float32) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_rfftfreq_f32(C.size_t(n), C.float(spacing), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// Fftshift is the Rust function fftshift for float64, called through rm_spectralcore_fftshift.
func Fftshift(x []spectralcore.Complex[float64], shape, axes []int) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_fftshift((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), &d), &d)
}

// FftshiftF32 is the Rust function fftshift for float32, called through rm_spectralcore_fftshift_f32.
func FftshiftF32(x []spectralcore.Complex[float32], shape, axes []int) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_fftshift_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), &d), &d)
}

// Ifftshift is the Rust function ifftshift for float64, called through rm_spectralcore_ifftshift.
func Ifftshift(x []spectralcore.Complex[float64], shape, axes []int) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_ifftshift((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), &d), &d)
}

// IfftshiftF32 is the Rust function ifftshift for float32, called through rm_spectralcore_ifftshift_f32.
func IfftshiftF32(x []spectralcore.Complex[float32], shape, axes []int) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_ifftshift_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), &d), &d)
}

// TransformAxes is the Rust function transform_axes for float64, called through rm_spectralcore_transform_axes.
func TransformAxes(x []spectralcore.Complex[float64], shape []int, kinds []spectralcore.AxisKind, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	kindsC := axisCodes(kinds)
	return check(C.rm_spectralcore_transform_axes((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.int32_t)(ptr(kindsC)), C.size_t(len(kinds)), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// TransformAxesF32 is the Rust function transform_axes for float32, called through rm_spectralcore_transform_axes_f32.
func TransformAxesF32(x []spectralcore.Complex[float32], shape []int, kinds []spectralcore.AxisKind, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	kindsC := axisCodes(kinds)
	return check(C.rm_spectralcore_transform_axes_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.int32_t)(ptr(kindsC)), C.size_t(len(kinds)), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// TransformAxesU is the Rust function transform_axes_u for float64, called through rm_spectralcore_transform_axes_u.
func TransformAxesU(x, stdDev []spectralcore.Complex[float64], shape []int, kinds []spectralcore.AxisKind, norm spectralcore.Norm, out []spectralcore.Complex[float64], variance []spectralcore.ComplexVariance[float64], scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	kindsC := axisCodes(kinds)
	return check(C.rm_spectralcore_transform_axes_u((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c64)(ptr(stdDev)), C.size_t(len(stdDev)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.int32_t)(ptr(kindsC)), C.size_t(len(kinds)), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance64)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// TransformAxesUF32 is the Rust function transform_axes_u for float32, called through rm_spectralcore_transform_axes_u_f32.
func TransformAxesUF32(x, stdDev []spectralcore.Complex[float32], shape []int, kinds []spectralcore.AxisKind, norm spectralcore.Norm, out []spectralcore.Complex[float32], variance []spectralcore.ComplexVariance[float32], scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	kindsC := axisCodes(kinds)
	return check(C.rm_spectralcore_transform_axes_u_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c32)(ptr(stdDev)), C.size_t(len(stdDev)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.int32_t)(ptr(kindsC)), C.size_t(len(kinds)), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance32)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// FftBatch is the Rust function fft_batch for float64, called through rm_spectralcore_fft_batch.
func FftBatch(x []spectralcore.Complex[float64], offsets []int, direction spectralcore.Direction, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	offsetsC := sizes(offsets)
	return check(C.rm_spectralcore_fft_batch((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(offsetsC)), C.size_t(len(offsets)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// FftBatchF32 is the Rust function fft_batch for float32, called through rm_spectralcore_fft_batch_f32.
func FftBatchF32(x []spectralcore.Complex[float32], offsets []int, direction spectralcore.Direction, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	offsetsC := sizes(offsets)
	return check(C.rm_spectralcore_fft_batch_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(offsetsC)), C.size_t(len(offsets)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// FftBatchU is the Rust function fft_batch_u for float64, called through rm_spectralcore_fft_batch_u.
func FftBatchU(x, stdDev []spectralcore.Complex[float64], offsets []int, direction spectralcore.Direction, norm spectralcore.Norm, out []spectralcore.Complex[float64], variance []spectralcore.ComplexVariance[float64], scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	offsetsC := sizes(offsets)
	return check(C.rm_spectralcore_fft_batch_u((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c64)(ptr(stdDev)), C.size_t(len(stdDev)), (*C.size_t)(ptr(offsetsC)), C.size_t(len(offsets)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance64)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// FftBatchUF32 is the Rust function fft_batch_u for float32, called through rm_spectralcore_fft_batch_u_f32.
func FftBatchUF32(x, stdDev []spectralcore.Complex[float32], offsets []int, direction spectralcore.Direction, norm spectralcore.Norm, out []spectralcore.Complex[float32], variance []spectralcore.ComplexVariance[float32], scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	offsetsC := sizes(offsets)
	return check(C.rm_spectralcore_fft_batch_u_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c32)(ptr(stdDev)), C.size_t(len(stdDev)), (*C.size_t)(ptr(offsetsC)), C.size_t(len(offsets)), C.int32_t(direction), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance32)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// NewPolar is the Rust function polar for float64, called through rm_spectralcore_polar.
func NewPolar(value spectralcore.Complex[float64], variance spectralcore.ComplexVariance[float64]) (spectralcore.Polar[float64], error) {
	var d C.rm_spectralcore_detail
	var res spectralcore.Polar[float64]
	if err := check(C.rm_spectralcore_polar(*(*C.rm_spectralcore_c64)(unsafe.Pointer(&value)), *(*C.rm_spectralcore_variance64)(unsafe.Pointer(&variance)), (*C.rm_spectralcore_polar64)(unsafe.Pointer(&res)), &d), &d); err != nil {
		return spectralcore.Polar[float64]{}, err
	}
	return res, nil
}

// NewPolarF32 is the Rust function polar for float32, called through rm_spectralcore_polar_f32.
func NewPolarF32(value spectralcore.Complex[float32], variance spectralcore.ComplexVariance[float32]) (spectralcore.Polar[float32], error) {
	var d C.rm_spectralcore_detail
	var res spectralcore.Polar[float32]
	if err := check(C.rm_spectralcore_polar_f32(*(*C.rm_spectralcore_c32)(unsafe.Pointer(&value)), *(*C.rm_spectralcore_variance32)(unsafe.Pointer(&variance)), (*C.rm_spectralcore_polar32)(unsafe.Pointer(&res)), &d), &d); err != nil {
		return spectralcore.Polar[float32]{}, err
	}
	return res, nil
}

// FftScratchLen is the Rust function fft_scratch_len for float64, called through rm_spectralcore_fft_scratch_len.
func FftScratchLen(n int) int {
	return int(C.rm_spectralcore_fft_scratch_len(C.size_t(n)))
}

// RealScratchLen is the Rust function real_scratch_len for float64, called through rm_spectralcore_real_scratch_len.
func RealScratchLen(n int, kind spectralcore.RealKind) int {
	return int(C.rm_spectralcore_real_scratch_len(C.size_t(n), C.int32_t(kind)))
}

// FftnScratchLen is the Rust function fftn_scratch_len for float64, called through rm_spectralcore_fftn_scratch_len.
func FftnScratchLen(shape, axes []int) int {
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return int(C.rm_spectralcore_fftn_scratch_len((*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes))))
}

// TransformAxesScratchLen is the Rust function transform_axes_scratch_len for float64, called through rm_spectralcore_transform_axes_scratch_len.
func TransformAxesScratchLen(shape []int, kinds []spectralcore.AxisKind) int {
	shapeC := sizes(shape)
	kindsC := axisCodes(kinds)
	return int(C.rm_spectralcore_transform_axes_scratch_len((*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.int32_t)(ptr(kindsC)), C.size_t(len(kinds))))
}

// FftBatchScratchLen is the Rust function fft_batch_scratch_len for float64, called through rm_spectralcore_fft_batch_scratch_len.
func FftBatchScratchLen(offsets []int) int {
	offsetsC := sizes(offsets)
	return int(C.rm_spectralcore_fft_batch_scratch_len((*C.size_t)(ptr(offsetsC)), C.size_t(len(offsets))))
}

// NextFastLen is the Rust function next_fast_len for float64, called through rm_spectralcore_next_fast_len.
func NextFastLen(n int) (int, error) {
	var d C.rm_spectralcore_detail
	var res C.size_t
	if err := check(C.rm_spectralcore_next_fast_len(C.size_t(n), &res, &d), &d); err != nil {
		return 0, err
	}
	if uint64(res) > math.MaxInt {
		return 0, &spectralcore.OverflowError{Function: "next_fast_len"}
	}
	return int(res), nil
}

// Rfftn is the Rust function rfftn for float64, called through rm_spectralcore_rfftn.
func Rfftn(x []float64, shape, axes []int, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_rfftn((*C.double)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// RfftnF32 is the Rust function rfftn_f32 for float32, called through rm_spectralcore_rfftn_f32.
func RfftnF32(x []float32, shape, axes []int, norm spectralcore.Norm, out, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_rfftn_f32((*C.float)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// RfftnU is the Rust function rfftn_u for float64, called through rm_spectralcore_rfftn_u.
func RfftnU(x, stdDev []float64, shape, axes []int, norm spectralcore.Norm, out []spectralcore.Complex[float64], variance []spectralcore.ComplexVariance[float64], scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_rfftn_u((*C.double)(ptr(x)), C.size_t(len(x)), (*C.double)(ptr(stdDev)), C.size_t(len(stdDev)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(norm), (*C.rm_spectralcore_c64)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance64)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// RfftnUF32 is the Rust function rfftn_u_f32 for float32, called through rm_spectralcore_rfftn_u_f32.
func RfftnUF32(x, stdDev []float32, shape, axes []int, norm spectralcore.Norm, out []spectralcore.Complex[float32], variance []spectralcore.ComplexVariance[float32], scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_rfftn_u_f32((*C.float)(ptr(x)), C.size_t(len(x)), (*C.float)(ptr(stdDev)), C.size_t(len(stdDev)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(norm), (*C.rm_spectralcore_c32)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_variance32)(ptr(variance)), C.size_t(len(variance)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// Irfftn is the Rust function irfftn for float64, called through rm_spectralcore_irfftn.
func Irfftn(x []spectralcore.Complex[float64], shape, axes []int, norm spectralcore.Norm, out []float64, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_irfftn((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// IrfftnF32 is the Rust function irfftn_f32 for float32, called through rm_spectralcore_irfftn_f32.
func IrfftnF32(x []spectralcore.Complex[float32], shape, axes []int, norm spectralcore.Norm, out []float32, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_irfftn_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// IrfftnU is the Rust function irfftn_u for float64, called through rm_spectralcore_irfftn_u.
func IrfftnU(x, stdDev []spectralcore.Complex[float64], shape, axes []int, norm spectralcore.Norm, out, outStdDev []float64, scratch []spectralcore.Complex[float64]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_irfftn_u((*C.rm_spectralcore_c64)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c64)(ptr(stdDev)), C.size_t(len(stdDev)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), (*C.double)(ptr(outStdDev)), C.size_t(len(outStdDev)), (*C.rm_spectralcore_c64)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// IrfftnUF32 is the Rust function irfftn_u_f32 for float32, called through rm_spectralcore_irfftn_u_f32.
func IrfftnUF32(x, stdDev []spectralcore.Complex[float32], shape, axes []int, norm spectralcore.Norm, out, outStdDev []float32, scratch []spectralcore.Complex[float32]) error {
	var d C.rm_spectralcore_detail
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return check(C.rm_spectralcore_irfftn_u_f32((*C.rm_spectralcore_c32)(ptr(x)), C.size_t(len(x)), (*C.rm_spectralcore_c32)(ptr(stdDev)), C.size_t(len(stdDev)), (*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes)), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), (*C.float)(ptr(outStdDev)), C.size_t(len(outStdDev)), (*C.rm_spectralcore_c32)(ptr(scratch)), C.size_t(len(scratch)), &d), &d)
}

// Hartley is the Rust function hartley for float64, called through rm_spectralcore_hartley.
func Hartley(x []float64, norm spectralcore.Norm, out []float64) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_hartley((*C.double)(ptr(x)), C.size_t(len(x)), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// HartleyF32 is the Rust function hartley_f32 for float32, called through rm_spectralcore_hartley_f32.
func HartleyF32(x []float32, norm spectralcore.Norm, out []float32) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_hartley_f32((*C.float)(ptr(x)), C.size_t(len(x)), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// InverseHartley is the Rust function inverse_hartley for float64, called through rm_spectralcore_inverse_hartley.
func InverseHartley(x []float64, norm spectralcore.Norm, out []float64) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_inverse_hartley((*C.double)(ptr(x)), C.size_t(len(x)), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// InverseHartleyF32 is the Rust function inverse_hartley_f32 for float32, called through rm_spectralcore_inverse_hartley_f32.
func InverseHartleyF32(x []float32, norm spectralcore.Norm, out []float32) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_inverse_hartley_f32((*C.float)(ptr(x)), C.size_t(len(x)), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// HartleyU is the Rust function hartley_u for float64, called through rm_spectralcore_hartley_u.
func HartleyU(x, stdDev []float64, norm spectralcore.Norm, out, outStdDev []float64) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_hartley_u((*C.double)(ptr(x)), C.size_t(len(x)), (*C.double)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), (*C.double)(ptr(outStdDev)), C.size_t(len(outStdDev)), &d), &d)
}

// HartleyUF32 is the Rust function hartley_u_f32 for float32, called through rm_spectralcore_hartley_u_f32.
func HartleyUF32(x, stdDev []float32, norm spectralcore.Norm, out, outStdDev []float32) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_hartley_u_f32((*C.float)(ptr(x)), C.size_t(len(x)), (*C.float)(ptr(stdDev)), C.size_t(len(stdDev)), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), (*C.float)(ptr(outStdDev)), C.size_t(len(outStdDev)), &d), &d)
}

// Mdct is the Rust function mdct for float64, called through rm_spectralcore_mdct.
func Mdct(x, window, out []float64) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_mdct((*C.double)(ptr(x)), C.size_t(len(x)), (*C.double)(ptr(window)), C.size_t(len(window)), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// MdctF32 is the Rust function mdct_f32 for float32, called through rm_spectralcore_mdct_f32.
func MdctF32(x, window, out []float32) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_mdct_f32((*C.float)(ptr(x)), C.size_t(len(x)), (*C.float)(ptr(window)), C.size_t(len(window)), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// Imdct is the Rust function imdct for float64, called through rm_spectralcore_imdct.
func Imdct(x, window, out []float64) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_imdct((*C.double)(ptr(x)), C.size_t(len(x)), (*C.double)(ptr(window)), C.size_t(len(window)), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// ImdctF32 is the Rust function imdct_f32 for float32, called through rm_spectralcore_imdct_f32.
func ImdctF32(x, window, out []float32) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_imdct_f32((*C.float)(ptr(x)), C.size_t(len(x)), (*C.float)(ptr(window)), C.size_t(len(window)), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// WalshHadamard is the Rust function walsh_hadamard for float64, called through rm_spectralcore_walsh_hadamard.
func WalshHadamard(x []float64, order spectralcore.WalshOrder, norm spectralcore.Norm, out []float64) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_walsh_hadamard((*C.double)(ptr(x)), C.size_t(len(x)), C.int32_t(order), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// WalshHadamardF32 is the Rust function walsh_hadamard_f32 for float32, called through rm_spectralcore_walsh_hadamard_f32.
func WalshHadamardF32(x []float32, order spectralcore.WalshOrder, norm spectralcore.Norm, out []float32) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_walsh_hadamard_f32((*C.float)(ptr(x)), C.size_t(len(x)), C.int32_t(order), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// InverseWalshHadamard is the Rust function inverse_walsh_hadamard for float64, called through rm_spectralcore_inverse_walsh_hadamard.
func InverseWalshHadamard(x []float64, order spectralcore.WalshOrder, norm spectralcore.Norm, out []float64) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_inverse_walsh_hadamard((*C.double)(ptr(x)), C.size_t(len(x)), C.int32_t(order), C.int32_t(norm), (*C.double)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// InverseWalshHadamardF32 is the Rust function inverse_walsh_hadamard_f32 for float32, called through rm_spectralcore_inverse_walsh_hadamard_f32.
func InverseWalshHadamardF32(x []float32, order spectralcore.WalshOrder, norm spectralcore.Norm, out []float32) error {
	var d C.rm_spectralcore_detail
	return check(C.rm_spectralcore_inverse_walsh_hadamard_f32((*C.float)(ptr(x)), C.size_t(len(x)), C.int32_t(order), C.int32_t(norm), (*C.float)(ptr(out)), C.size_t(len(out)), &d), &d)
}

// RfftnScratchLen is the Rust function rfftn_scratch_len for float64, called through rm_spectralcore_rfftn_scratch_len.
func RfftnScratchLen(shape, axes []int) int {
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return int(C.rm_spectralcore_rfftn_scratch_len((*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes))))
}

// IrfftnScratchLen is the Rust function irfftn_scratch_len for float64, called through rm_spectralcore_irfftn_scratch_len.
func IrfftnScratchLen(shape, axes []int) int {
	shapeC := sizes(shape)
	axesC := sizes(axes)
	return int(C.rm_spectralcore_irfftn_scratch_len((*C.size_t)(ptr(shapeC)), C.size_t(len(shape)), (*C.size_t)(ptr(axesC)), C.size_t(len(axes))))
}
