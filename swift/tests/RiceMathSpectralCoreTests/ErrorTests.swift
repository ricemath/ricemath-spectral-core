import XCTest
@testable import RiceMathSpectralCore

final class ErrorTests: XCTestCase {
    func testNegativeStdDev() {
        XCTAssertThrowsError(try fftU([1, 0, 2, 0] as [Double], stdDev: [-1, -1], .forward, .backward)) { error in
            guard let e = error as? SpectralError else { return XCTFail("wrong error type \(error)") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.argument, "std_dev")
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testZeroValueInPolar() {
        XCTAssertThrowsError(try polar(re: 0.0, im: 0.0, varRe: 1.0, varIm: 1.0, covariance: 0.0)) { error in
            let e = error as? SpectralError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.argument, "value")
        }
    }

    func testOddLengthOfComplexData() {
        XCTAssertThrowsError(try fft([0, 0, 0] as [Double], .forward, .backward)) { error in
            XCTAssertEqual((error as? SpectralError)?.kind, .length)
        }
        XCTAssertThrowsError(try fft([0, 0, 0] as [Float], .forward, .backward)) { error in
            XCTAssertEqual((error as? SpectralError)?.kind, .length)
        }
    }

    func testNegativeCount() {
        XCTAssertThrowsError(try fftfreq(-1, spacing: 1.0 as Double)) { error in
            XCTAssertEqual((error as? SpectralError)?.argument, "n")
        }
    }

    func testEmptyInputIsALengthError() {
        // The library refuses an empty array; the error names the argument.
        XCTAssertThrowsError(try fft([] as [Double], .forward, .backward)) { error in
            XCTAssertEqual((error as? SpectralError)?.kind, .length)
        }
        XCTAssertThrowsError(try rfft([] as [Float], .backward)) { error in
            XCTAssertEqual((error as? SpectralError)?.kind, .length)
        }
    }
}
