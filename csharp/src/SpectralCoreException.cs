// The error type of the library.
using System.Text;

namespace RiceMath.SpectralCore;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An argument has a value that the function rejects.</summary>
    InvalidInput = 1,

    /// <summary>A length is wrong.</summary>
    Length = 2,

    /// <summary>A size overflows.</summary>
    Overflow = 3,

    /// <summary>A required pointer is null.</summary>
    NullPointer = 4,

    /// <summary>An internal error.</summary>
    Internal = 5,
}

/// <summary>A call of the C library failed. It has the fields of the C error detail.</summary>
public sealed class SpectralCoreException : Exception
{
    /// <summary>Make an error.</summary>
    /// <param name="kind">The error kind.</param>
    /// <param name="argument">The name of the argument.</param>
    /// <param name="reason">The reason.</param>
    public SpectralCoreException(ErrorKind kind, string argument, string reason)
        : base(kind + ": " + argument + " " + reason)
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the name of the argument that caused the error.</summary>
    public string Argument { get; }

    /// <summary>Gets the reason.</summary>
    public string Reason { get; }

    internal static unsafe SpectralCoreException From(int status, Detail* detail)
    {
        int code = detail->Kind != 0 ? detail->Kind : status;
        ErrorKind kind = code is >= 1 and <= 5 ? (ErrorKind)code : ErrorKind.Internal;
        string argument = Text(detail->Argument, 32);
        string reason = Text(detail->Reason, 64);
        return new SpectralCoreException(kind, argument, reason);
    }

    private static unsafe string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }
}
