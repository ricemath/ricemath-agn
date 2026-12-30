using System;
using System.Runtime.InteropServices;
using System.Text;

namespace Ricemath.Agn;

/// <summary>A number with a standard deviation (0 for an exact number).</summary>
public readonly record struct Measured(double Value, double StdDev = 0.0)
{
    internal RmMeasured Raw => new() { Value = Value, StdDev = StdDev };

    public static implicit operator Measured(double value) => new(value, 0.0);
}

/// <summary>The kind of the warning of a result.</summary>
public enum WarningKind
{
    None = 0,
    NearLimit = 1,
    OutsideCalibration = 2,
}

/// <summary>A result with a standard deviation and a warning.</summary>
public readonly record struct Uncertain(double Value, double StdDev, WarningKind Warning, string? WarningInput)
{
    internal static unsafe Uncertain From(RmUncertain u) =>
        new(u.Value, u.StdDev, (WarningKind)u.WarningKind, Text.Static(u.WarningInput, u.WarningInputLen));
}

/// <summary>The three parts of an uncertainty and their total.</summary>
public readonly record struct Budget(double Value, double FromInputs, double FromSettings, double Scatter,
    double Total, WarningKind Warning, string? WarningInput)
{
    internal static unsafe Budget From(RmBudget b) =>
        new(b.Value, b.FromInputs, b.FromSettings, b.Scatter, b.Total, (WarningKind)b.WarningKind,
            Text.Static(b.WarningInput, b.WarningInputLen));
}

/// <summary>An error of the library: the kind, the argument and the reason.</summary>
public sealed class AgnException : Exception
{
    public AgnException(string kind, string? argument, string? reason, int status = 0, uint line = 0)
        : base(kind + (argument is null ? "" : " (" + argument + ")") + (reason is null ? "" : ": " + reason))
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
        Status = status;
        Line = line;
    }

    public string Kind { get; }

    public string? Argument { get; }

    public string? Reason { get; }

    public int Status { get; }

    /// <summary>The line of a settings text error, or 0.</summary>
    public uint Line { get; }

    internal static unsafe AgnException From(int status, RmDetail d) =>
        new(StatusNames.Of(status), Text.Static(d.Argument, d.ArgumentLen), Text.Static(d.Reason, d.ReasonLen), status, d.Line);
}

internal static class Text
{
    internal static byte[] Utf8(string s)
    {
        var raw = Encoding.UTF8.GetBytes(s);
        return raw.Length == 0 ? new byte[1] : raw;
    }

    internal static nuint Length(string s) => (nuint)Encoding.UTF8.GetByteCount(s);

    internal static unsafe string? Static(byte* p, nuint n) =>
        p is null ? null : Encoding.UTF8.GetString(p, (int)n);
}
