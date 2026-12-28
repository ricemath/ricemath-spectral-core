import Foundation
import XCTest
@testable import RiceMathSpectralCore

private func fixtureLines() throws -> [String] {
    try repositoryText("tests/fixtures/values.tsv").components(separatedBy: "\n")
}

final class ReplayTests: XCTestCase {
    func testReplayOfTheFixtureRows() throws {
        let result = try replay(try fixtureLines())
        XCTAssertGreaterThanOrEqual(result.rows, 200, "too few rows")
        print("replay: \(result.rows) rows, functions: \(result.functions.sorted().joined(separator: " "))")
    }

    func testFourThreadsGiveTheSameResult() async throws {
        let lines = try fixtureLines()
        let total = try replay(lines).rows
        let counts = try await withThrowingTaskGroup(of: Int.self) { group in
            for _ in 0..<4 {
                group.addTask { try replay(lines).rows }
            }
            var all: [Int] = []
            for try await n in group { all.append(n) }
            return all
        }
        XCTAssertEqual(counts.count, 4)
        XCTAssertTrue(counts.allSatisfy { $0 == total }, "thread counts \(counts) differ from \(total)")
    }

    func testTheExampleOfThePage() throws {
        let samples: [Double] = [1, 0, 2, 0, 3, 0, 4, 0]
        let got = try fft(samples, .forward, .backward)
        XCTAssertEqual(got, [10, 0, -2, 2, -2, 0, -2, -2])
    }
}
