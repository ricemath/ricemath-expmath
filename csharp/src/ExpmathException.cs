using System.Text;

namespace RiceMath.Expmath;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>The function has no value for the input.</summary>
    NoValue = 2,

    /// <summary>A pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The library stopped on an internal fault.</summary>
    Panic = 4,

    /// <summary>The library gave a kind that this binding does not know.</summary>
    UnknownError = 5,
}

/// <summary>The one error of the library: the kind and the fields of the C error detail.</summary>
public sealed class ExpmathException : Exception
{
    internal ExpmathException(ErrorKind kind, int position, uint set, ulong expected, ulong found, ulong index,
        double expectedValue, double foundValue, string field, string reason)
        : base(kind + (field.Length > 0 ? " (" + field + ")" : string.Empty) + ": " + reason)
    {
        Kind = kind;
        Position = position;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
    }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The zero-based position of the C parameter, or -1 when no parameter applies.</summary>
    public int Position { get; }

    /// <summary>The bits that tell which numeric fields the library set.</summary>
    public uint Set { get; }

    /// <summary>The expected count or size, when set.</summary>
    public ulong Expected { get; }

    /// <summary>The count or size found, when set.</summary>
    public ulong Found { get; }

    /// <summary>The index of the item at fault, when set.</summary>
    public ulong Index { get; }

    /// <summary>The expected number, when set.</summary>
    public double ExpectedValue { get; }

    /// <summary>The number found, when set.</summary>
    public double FoundValue { get; }

    /// <summary>The name of the input at fault.</summary>
    public string Field { get; }

    /// <summary>The reason, in a short sentence.</summary>
    public string Reason { get; }

    internal static string Text(ReadOnlySpan<byte> bytes)
    {
        int n = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(n < 0 ? bytes : bytes[..n]);
    }
}
