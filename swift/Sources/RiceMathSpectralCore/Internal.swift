import CRiceMathSpectralCore

/// Memory that is freed when the arena goes away.
final class Arena {
    private var blocks: [UnsafeMutableRawPointer] = []

    /// A copy of an array. It has room for at least one item, so the pointer is never null.
    func array<T>(_ items: [T]) -> UnsafeMutablePointer<T> {
        let p = UnsafeMutablePointer<T>.allocate(capacity: Swift.max(items.count, 1))
        blocks.append(UnsafeMutableRawPointer(p))
        if let first = items.first {
            p.initialize(repeating: first, count: items.count)
            for (i, item) in items.enumerated() { p[i] = item }
        }
        return p
    }

    /// A block of `n` items, all set to `zero`.
    func zeros<T>(_ n: Int, _ zero: T) -> UnsafeMutablePointer<T> {
        let p = UnsafeMutablePointer<T>.allocate(capacity: Swift.max(n, 1))
        blocks.append(UnsafeMutableRawPointer(p))
        p.initialize(repeating: zero, count: Swift.max(n, 1))
        return p
    }

    func detail() -> UnsafeMutablePointer<rm_spectralcore_detail> {
        zeros(1, rm_spectralcore_detail())
    }

    deinit {
        for b in blocks { b.deallocate() }
    }
}

/// View a block as another C type with the same layout.
func cast<A, B>(_ p: UnsafeMutablePointer<A>, _ type: B.Type) -> UnsafeMutablePointer<B> {
    UnsafeMutableRawPointer(p).assumingMemoryBound(to: B.self)
}

func read<T>(_ p: UnsafeMutablePointer<T>, _ n: Int) -> [T] {
    Array(UnsafeBufferPointer(start: p, count: n))
}

private func text<T>(_ p: UnsafePointer<T>, _ max: Int) -> String {
    let raw = UnsafeRawPointer(p).assumingMemoryBound(to: UInt8.self)
    var out: [UInt8] = []
    for i in 0..<max {
        if raw[i] == 0 { break }
        out.append(raw[i])
    }
    return String(decoding: out, as: UTF8.self)
}

/// Throw the error of a failed call.
func check(_ status: Int32, _ det: UnsafeMutablePointer<rm_spectralcore_detail>) throws {
    if status == 0 { return }
    let code = det.pointee.kind == 0 ? status : det.pointee.kind
    let kind = SpectralErrorKind(rawValue: code) ?? .internalFault
    let argument = withUnsafePointer(to: &det.pointee.argument) { text($0, 32) }
    let reason = withUnsafePointer(to: &det.pointee.reason) { text($0, 64) }
    throw SpectralError(kind: kind, argument: argument, reason: reason)
}

/// The number of complex values in an array of re, im pairs.
func ccount<T>(_ v: [T], _ name: String) throws -> Int {
    if v.count & 1 != 0 {
        throw SpectralError(kind: .length, argument: name, reason: "must hold re, im pairs")
    }
    return v.count / 2
}

/// A count that is not negative.
func count(_ n: Int, _ name: String) throws -> Int {
    if n < 0 { throw SpectralError(kind: .invalidInput, argument: name, reason: "must not be negative") }
    return n
}

/// The number of items in an array with this shape.
func itemCount(_ shape: [Int]) throws -> Int {
    var p = 1
    for v in shape {
        _ = try count(v, "shape")
        let (r, over) = p.multipliedReportingOverflow(by: v)
        if over || r > Int(Int32.max) {
            throw SpectralError(kind: .overflow, argument: "shape", reason: "has too many items")
        }
        p = r
    }
    return p
}

/// The number of complex values that rfftn makes.
func halfCount(_ shape: [Int], _ axes: [Int]) throws -> Int {
    let n = try itemCount(shape)
    guard let last = axes.last, last >= 0, last < shape.count, shape[last] != 0 else { return n }
    return n / shape[last] * (shape[last] / 2 + 1)
}
