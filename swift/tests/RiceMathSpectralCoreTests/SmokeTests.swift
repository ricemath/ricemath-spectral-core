import XCTest
@testable import RiceMathSpectralCore

final class SmokeTests: XCTestCase {
    func testFft() throws {
        XCTAssertEqual(try fft([1, 0, 2, 0], .forward, .backward).count, 4)
    }
}
