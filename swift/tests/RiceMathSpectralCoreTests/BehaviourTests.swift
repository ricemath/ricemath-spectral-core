import XCTest
@testable import RiceMathSpectralCore

/// Checks of functions that have no replay data: a round trip or a known value.
/// The replay test prints the functions that the data covers; the functions below have no data in the fixture file.
final class BehaviourTests: XCTestCase {
    private func close(_ a: [Double], _ b: [Double], _ tol: Double = 1e-9, file: StaticString = #filePath,
        line: UInt = #line) {
        XCTAssertEqual(a.count, b.count, file: file, line: line)
        for (x, y) in zip(a, b) { XCTAssertEqual(x, y, accuracy: tol, file: file, line: line) }
    }

    func testRoundTrips() throws {
        let x: [Double] = [1, 2, 3, 4, 5, 6, 7, 8]
        // No replay data for these: the round trip is the proof.
        close(try inverseHartley(try hartley(x, .backward), .backward), x)
        close(try inverseWalshHadamard(try walshHadamard(x, .natural, .backward), .natural, .backward), x)
        close(try inverseWalshHadamard(try walshHadamard(x, .sequency, .ortho), .sequency, .ortho), x)
        close(try irfft(try rfft(x, .backward), .backward, n: 8), x)
        close(try inverseRealTransform(try realTransform(x, .dct2, .ortho), .dct2, .ortho), x)
        close(try fft(try fft(x, .forward, .backward), .inverse, .backward), x)
        let shape = [2, 2], axes = [0, 1]
        let c: [Double] = [1, 0, 2, 0, 3, 0, 4, 0]
        close(try fftn(try fftn(c, shape: shape, axes: axes, .forward, .backward), shape: shape, axes: axes, .inverse,
            .backward), c)
        close(try irfftn(try rfftn([1, 2, 3, 4] as [Double], shape: shape, axes: axes, .backward), shape: shape, axes: axes,
            .backward), [1, 2, 3, 4])
    }

    func testFloatRoundTrips() throws {
        let x: [Float] = [1, 2, 3, 4, 5, 6, 7, 8]
        let back = try irfft(try rfft(x, .backward), .backward, n: 8)
        for (g, w) in zip(back, x) { XCTAssertEqual(g, w, accuracy: 1e-4) }
        let h = try inverseHartley(try hartley(x, .backward), .backward)
        for (g, w) in zip(h, x) { XCTAssertEqual(g, w, accuracy: 1e-4) }
    }

    func testShiftAndBatchAndMdct() throws {
        let x: [Double] = [0, 0, 1, 0, 2, 0, 3, 0]
        close(try ifftshift(try fftshift(x, shape: [4], axes: [0]), shape: [4], axes: [0]), x)
        XCTAssertEqual(try fftshift(x, shape: [4], axes: [0]), [2, 0, 3, 0, 0, 0, 1, 0])
        let batch = try fftBatch([1, 0, 2, 0, 3, 0] as [Double], offsets: [0, 2, 3], .forward, .backward)
        close(batch, [3, 0, -1, 0, 3, 0])
        let w = [Double](repeating: 1, count: 8)
        XCTAssertEqual(try mdct([1, 2, 3, 4, 5, 6, 7, 8] as [Double], window: w).count, 4)
        XCTAssertEqual(try imdct([1, 2, 3, 4] as [Double], window: [Double](repeating: 1, count: 8)).count, 8)
    }

    func testUncertaintyCalls() throws {
        let x: [Double] = [1, 0, 2, 0]
        let r = try fftU(x, stdDev: [0.5, 0.5], .forward, .backward)
        XCTAssertEqual(r.values, [3, 0, -1, 0])
        XCTAssertEqual(r.variance.count, 6)
        XCTAssertEqual(r.variance[0], 0.5, accuracy: 1e-12)
        let real = try hartleyU([1, 2, 3, 4] as [Double], stdDev: [0.1], .backward)
        XCTAssertEqual(real.stdDev.count, 4)
        XCTAssertEqual(try irfftU([1, 0, 0, 0, 0, 0] as [Double], stdDev: [0.1, 0.1], .backward, n: 4).values.count, 4)
    }

    func testPolarResult() throws {
        let p = try polar(re: 3.0, im: 4.0, varRe: 0.01, varIm: 0.01, covariance: 0.0)
        XCTAssertEqual(p.amplitude, 5, accuracy: 1e-12)
        XCTAssertEqual(p.amplitudeStdDev, 0.1, accuracy: 1e-12)
        let q = try polar(re: 3.0 as Float, im: 4.0, varRe: 0.01, varIm: 0.01, covariance: 0.0)
        XCTAssertEqual(q.amplitude, 5, accuracy: 1e-5)
    }
}
