import Foundation
import XCTest
@testable import RiceMathSpectralCore

/// The root of the repository, found from the place of this file.
func repositoryRoot(_ file: String = #filePath) -> URL {
    var url = URL(fileURLWithPath: file)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}

/// Read a text file of the repository. A missing file is an error.
func repositoryText(_ path: String) throws -> String {
    try String(contentsOf: repositoryRoot().appendingPathComponent(path), encoding: .utf8)
}

struct ReplayFault: Error, CustomStringConvertible {
    let description: String
}

private let eps = Double.ulpOfOne

private func nums(_ s: String) -> [Double] {
    s.isEmpty ? [] : s.split(separator: ",", omittingEmptySubsequences: false).map { Double($0)! }
}

private func ints(_ s: String) -> [Int] { nums(s).map { Int($0) } }

private func near(_ got: [Double], _ want: [Double], _ factor: Double, _ scale: Double, _ what: String) throws {
    guard got.count == want.count else { throw ReplayFault(description: "\(what): length \(got.count) != \(want.count)") }
    let limit = factor * eps * scale
    for i in 0..<got.count where !(abs(got[i] - want[i]) <= limit) {
        throw ReplayFault(description: "\(what): \(got[i]) != \(want[i])")
    }
}

private func widen(_ f: [Float]) -> [Double] { f.map { Double($0) } }
private func narrow(_ d: [Double]) -> [Float] { d.map { Float($0) } }

private func direction(_ s: String) -> Direction { s == "forward" ? .forward : .inverse }

private func norm(_ s: String) -> Norm {
    switch s {
    case "ortho": return .ortho
    case "forward": return .forward
    default: return .backward
    }
}

private func kind(_ s: String) -> Kind { Kind.allCases.first { "\($0)" == s }! }

private func axis(_ s: String) -> Axis {
    switch s {
    case "none": return .none
    case "fft": return .fft
    case "ifft": return .ifft
    default: return .real(kind(s))
    }
}

/// The result of one pass over the data.
struct ReplayResult: Sendable {
    var rows = 0
    var functions: Set<String> = []
}

/// Replay the rows of tests/fixtures/values.tsv with the tolerances of the Java test.
func replay(_ lines: [String]) throws -> ReplayResult {
    var result = ReplayResult()
    for line in lines {
        if line.isEmpty || line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
        let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        let a = f[1].split(separator: ";", omittingEmptySubsequences: false).map(String.init)
        let want = nums(f[3])
        let scale = f[4].isEmpty ? 1.0 : Double(f[4])!
        switch f[0] {
        case "dft":
            let x = nums(a[2])
            try near(try dftDirect(x, direction(a[0]), norm(a[1])), want, 8, scale, "dft_direct")
            try near(try fft(x, direction(a[0]), norm(a[1])), want, 16, scale, "fft")
            try near(widen(try fft(narrow(x), direction(a[0]), norm(a[1]))), want, 16 * 1.0e8, scale, "fft f32")
            result.functions.formUnion(["dft_direct", "fft", "fft_f32"])
        case "rfft":
            try near(try rfft(nums(a[0]), .backward), want, 16, scale, "rfft")
            try near(widen(try rfft(narrow(nums(a[0])), .backward)), want, 16 * 1.0e8, scale, "rfft f32")
            result.functions.formUnion(["rfft", "rfft_f32"])
        case "real_transform":
            try near(try realTransform(nums(a[1]), kind(a[0]), .backward), want, 48, scale, "real_transform")
            try near(widen(try realTransform(narrow(nums(a[1])), kind(a[0]), .backward)), want, 48 * 1.0e8, scale,
                "real_transform f32")
            result.functions.formUnion(["real_transform", "real_transform_f32"])
        case "fftn":
            try near(try fftn(nums(a[2]), shape: ints(a[0]), axes: ints(a[1]), .forward, .backward), want, 16, scale, "fftn")
            result.functions.insert("fftn")
        case "mixed":
            let kinds = a[1].split(separator: ",").map { axis(String($0)) }
            try near(try transformAxes(nums(a[2]), shape: ints(a[0]), kinds: kinds, .backward), want, 16, scale,
                "transform_axes")
            result.functions.insert("transform_axes")
        case "dft_u":
            let sd = nums(a[1])
            var got = try dftDirectU(Array(repeating: 0.0, count: sd.count), stdDev: sd, direction(a[0]), .backward).variance
            if direction(a[0]) == .inverse {
                // The rows have no factor; the inverse has 1 / n, so its square goes back out.
                let n = Double(sd.count) / 2.0
                for i in 0..<got.count { got[i] *= n * n }
            }
            try near(got, want, 16, scale, "dft_direct_u")
            result.functions.insert("dft_direct_u")
        case "fftfreq":
            try near(try fftfreq(Int(a[0])!, spacing: Double(a[1])!), want, 0, 1.0, "fftfreq")
            result.functions.insert("fftfreq")
        case "rfftfreq":
            try near(try rfftfreq(Int(a[0])!, spacing: Double(a[1])!), want, 0, 1.0, "rfftfreq")
            result.functions.insert("rfftfreq")
        case "next_fast_len":
            let got = try nextFastLen(Int(a[0])!)
            if got != Int(want[0]) { throw ReplayFault(description: "next_fast_len \(a[0]): \(got)") }
            result.functions.insert("next_fast_len")
        case "polar":
            let v = nums(f[1].replacingOccurrences(of: ";", with: ","))
            let p = try polar(re: v[0], im: v[1], varRe: v[2], varIm: v[3], covariance: v[4])
            let got = [p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev]
            for i in 0..<4 where !(abs(got[i] - want[i]) <= 1e-14 * (1 + abs(want[i]))) {
                throw ReplayFault(description: "polar \(got[i]) != \(want[i])")
            }
            result.functions.insert("polar")
        default:
            throw ReplayFault(description: "unknown fixture function \(f[0])")
        }
        result.rows += 1
    }
    return result
}
