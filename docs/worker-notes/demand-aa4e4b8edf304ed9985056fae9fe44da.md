# Notes: SPECTRALCORE-GO-3 (fourier.rs and axes.rs in Go)
- Plan: port src/kernel.rs to go/kernel.go, src/fourier.rs to go/fourier.go, src/axes.rs to go/axes.go; tests in go/fourier_test.go and go/axes_test.go (replay + ports).
- Names follow the Go rule: Fft, FftU, Rfft, Fftn, Fftfreq ... (no package prefix).
- Read all Rust sources and the Go helpers (turn 8); now writing kernel.go.
- kernel.go, fourier.go written (turn 12); next axes.go then tests
- fourier_test.go passes (turn 18); writing axes_test.go
