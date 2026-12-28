import RiceMathSpectralCore

func show(_ values: [Double]) -> String {
    "[" + values.map { String(($0 * 10000).rounded() / 10000 + 0.0) }.joined(separator: ", ") + "]"
}

do {
    let spectrum = try fft([1, 0, 2, 0, 3, 0, 4, 0], .forward, .backward)
    print("fft:", show(spectrum))
    let p = try polar(re: 3, im: 4, varRe: 0.01, varIm: 0.01, covariance: 0)
    print("polar:", show([p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev]))
    _ = try fft([1, 0, 2], .forward, .backward)
} catch let error as SpectralError {
    print("error:", error.kind, error.argument)
}
