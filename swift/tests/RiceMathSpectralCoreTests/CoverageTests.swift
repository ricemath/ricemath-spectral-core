import Foundation
import XCTest

/// Each function of the C headers has a call in the wrapper or a line in swift/not-in-this-package.tsv,
/// and a line in the table of swift/README.md.
final class CoverageTests: XCTestCase {
    private func headerNames() throws -> [String] {
        let header = try repositoryText("capi/include/ricemath_spectral_core.h")
        let re = try NSRegularExpression(pattern: "rm_spectralcore_([a-z0-9_]+)\\(")
        let range = NSRange(header.startIndex..., in: header)
        var names = Set<String>()
        for m in re.matches(in: header, range: range) {
            names.insert(String(header[Range(m.range(at: 1), in: header)!]))
        }
        return names.sorted()
    }

    private func wrapperSource() throws -> String {
        let dir = repositoryRoot().appendingPathComponent("swift/Sources/RiceMathSpectralCore")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path).filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no wrapper source")
        return try files.sorted().map { try String(contentsOf: dir.appendingPathComponent($0), encoding: .utf8) }
            .joined(separator: "\n")
    }

    private func notInPackage() throws -> [String: String] {
        var out: [String: String] = [:]
        for line in try repositoryText("swift/not-in-this-package.tsv").components(separatedBy: "\n") where !line.isEmpty {
            let f = line.components(separatedBy: "\t")
            XCTAssertEqual(f.count, 2, "bad line in not-in-this-package.tsv: \(line)")
            XCTAssertFalse(f.last?.isEmpty ?? true, "no reason for \(f[0])")
            out[f[0]] = f.last
        }
        return out
    }

    private func swiftName(_ cName: String) -> String {
        var base = cName.hasSuffix("_f32") ? String(cName.dropLast(4)) : cName
        let u = base.hasSuffix("_u")
        if u { base = String(base.dropLast(2)) }
        let parts = base.split(separator: "_").map(String.init)
        let camel = parts[0] + parts.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
        return camel + (u ? "U" : "")
    }

    func testEveryFunctionOfTheHeadersIsCoveredAndOnThePage() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "the header parse found no function")
        let source = try wrapperSource()
        let skipped = try notInPackage()
        let page = try repositoryText("swift/README.md")
        var missing: [String] = []
        for name in names {
            if let reason = skipped[name] {
                if !page.contains("`\(name)`") { missing.append("\(name): not on the page, reason: \(reason)") }
                if source.contains("rm_spectralcore_\(name)(") { missing.append("\(name): has a call and a tsv line") }
                continue
            }
            if !source.contains("rm_spectralcore_\(name)(") { missing.append("\(name): no call in the wrapper") }
            let s = swiftName(name)
            if !page.contains("`\(s)`") { missing.append("\(name): `\(s)` is not on the page") }
        }
        XCTAssertTrue(missing.isEmpty, "functions with no call, no reason or no page line:\n" + missing.joined(separator: "\n"))
        for name in skipped.keys where !names.contains(name) {
            XCTFail("not-in-this-package.tsv names \(name), which is not in the headers")
        }
    }
}
