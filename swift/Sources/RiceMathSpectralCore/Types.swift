import CRiceMathSpectralCore

/// The kind of an error that the library reports.
public enum SpectralErrorKind: Int32, Sendable {
    /// An input value is not valid.
    case invalidInput = 1
    /// A length is not valid.
    case length = 2
    /// A size does not fit in the result.
    case overflow = 3
    /// A pointer was null.
    case nullPointer = 4
    /// An internal fault.
    case internalFault = 5
}

/// The error that each function throws.
public struct SpectralError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: SpectralErrorKind
    /// The name of the argument that is wrong.
    public let argument: String
    /// The reason, in a short text.
    public let reason: String

    /// Make an error.
    public init(kind: SpectralErrorKind, argument: String, reason: String) {
        self.kind = kind
        self.argument = argument
        self.reason = reason
    }

    /// The error as text.
    public var description: String { "\(kind): \(argument) \(reason)" }
}

/// The direction of a Fourier transform.
public enum Direction: Int32, Sendable {
    /// The forward transform.
    case forward = 0
    /// The inverse transform.
    case inverse = 1
}

/// The scale of a transform, with the names of numpy.
public enum Norm: Int32, Sendable {
    /// No scale on the forward transform.
    case backward = 0
    /// The scale 1 / sqrt(n) both ways.
    case ortho = 1
    /// No scale on the inverse transform.
    case forward = 2
}

/// The kind of a real transform.
public enum Kind: Int32, Sendable, CaseIterable {
    case dct1 = 0, dct2, dct3, dct4, dst1, dst2, dst3, dst4
    case dct5, dct6, dct7, dct8, dst5, dst6, dst7, dst8
}

/// The order of a Walsh-Hadamard transform.
public enum Order: Int32, Sendable {
    /// Natural (Hadamard) order.
    case natural = 0
    /// Order by sequency.
    case sequency = 1
}

/// What `transformAxes` does on one axis.
public enum Axis: Sendable, Equatable {
    /// No transform.
    case none
    /// The forward Fourier transform.
    case fft
    /// The inverse Fourier transform.
    case ifft
    /// A real transform of the given kind.
    case real(Kind)

    var code: Int32 {
        switch self {
        case .none: return 0
        case .fft: return 1
        case .ifft: return 2
        case .real(let kind): return 3 + kind.rawValue
        }
    }
}

/// Complex values (re, im pairs) and their variances (re, im, covariance triples).
public struct ComplexU<T: Sendable>: Sendable {
    /// The values: re, im pairs.
    public let values: [T]
    /// The variances: re, im, covariance triples.
    public let variance: [T]
}

/// Real values and their standard deviations.
public struct RealU<T: Sendable>: Sendable {
    /// The values.
    public let values: [T]
    /// The standard deviations.
    public let stdDev: [T]
}

/// Amplitude and phase of a complex value, with their standard deviations.
public struct Polar<T: Sendable>: Sendable {
    /// The amplitude.
    public let amplitude: T
    /// The standard deviation of the amplitude.
    public let amplitudeStdDev: T
    /// The phase in radians.
    public let phase: T
    /// The standard deviation of the phase.
    public let phaseStdDev: T
}

/// The next length at or above `n` that is a product of 2, 3 and 5.
public func nextFastLen(_ n: Int) throws -> Int {
    let a = Arena()
    let det = a.detail()
    let out = a.zeros(1, 0)
    try check(rm_spectralcore_next_fast_len(try count(n, "n"), out, det), det)
    return out.pointee
}
