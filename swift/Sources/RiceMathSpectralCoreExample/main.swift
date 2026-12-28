import RiceMathSpectralCore

func show(_ values: [Double]) -> String {
    // Four decimals, with no use of the math library.
    "[" + values.map { String(Double(Int($0 * 10000 + ($0 < 0 ? -0.5 : 0.5))) / 10000 + 0.0) }
        .joined(separator: ", ") + "]"
}

do {
    let samples: [Double] = [1, 0, 2, 0, 3, 0, 4, 0]
    let spectrum = try fft(samples, .forward, .backward)
    print("fft:", show(spectrum))
    let p = try polar(re: 3, im: 4, varRe: 0.01, varIm: 0.01, covariance: 0)
    print("polar:", show([p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev]))
    let odd: [Double] = [1, 0, 2]
    _ = try fft(odd, .forward, .backward)
} catch let error as SpectralError {
    print("error:", error.kind, error.argument)
}
