using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;

namespace Ricemath.Agn;

/// <summary>The description of one setting.</summary>
public readonly record struct SettingInfo(string Key, string Unit, string Citation, string Locator, string Text, bool Exact);

/// <summary>A block of settings (the constants of the papers). The parser is the one of the C library.</summary>
public sealed unsafe class Settings : IDisposable
{
    private static Settings? userDefault;
    private void* block;

    private Settings()
    {
        nuint size, align;
        var d = default(RmDetail);
        Check(Native.RmAgnSettingsSize(&size, &d), d);
        Check(Native.RmAgnSettingsAlign(&align, &d), d);
        block = NativeMemory.AlignedAlloc(size, align);
        Check(Native.RmAgnSettingsDefault(block, &d), d);
    }

    internal void* Pointer => block;

    /// <summary>A new block with the default settings of the library.</summary>
    public static Settings Defaults() => new();

    /// <summary>The settings of this process for a call with no settings argument, or null.</summary>
    public static Settings? Current => userDefault;

    /// <summary>Sets the settings that a call with no settings argument uses (null: the defaults of the library).</summary>
    public static void SetDefault(Settings? settings) => userDefault = settings;

    /// <summary>Settings from a YAML file (the section "agn").</summary>
    public static Settings FromFile(string path)
    {
        string text;
        try
        {
            text = File.ReadAllText(path, Encoding.UTF8);
        }
        catch (IOException e)
        {
            throw new AgnException("FileError", path, e.Message);
        }

        var s = new Settings();
        s.ApplyYaml(text);
        return s;
    }

    /// <summary>Settings from the variables RICEMATH_AGN_* of the environment.</summary>
    public static Settings FromEnvironment()
    {
        var sb = new StringBuilder();
        foreach (System.Collections.DictionaryEntry e in Environment.GetEnvironmentVariables())
        {
            sb.Append(e.Key).Append('=').Append(e.Value).Append('\n');
        }

        var s = new Settings();
        s.ApplyEnvText(sb.ToString());
        return s;
    }

    private static readonly Lazy<Settings> LibraryDefaults = new(() => new Settings());

    internal static Settings ResolveOrDefault(Settings? given) => given ?? userDefault ?? LibraryDefaults.Value;

    internal static Settings? Resolve(Settings? given) => given ?? userDefault;

    /// <summary>Applies YAML text. Returns the number of keys applied. An error leaves the settings as they were.</summary>
    public int ApplyYaml(string yaml) => Apply(yaml, true);

    /// <summary>Applies text of lines NAME=value. Returns the number of keys applied.</summary>
    public int ApplyEnvText(string text) => Apply(text, false);

    private int Apply(string text, bool yaml)
    {
        var b = Text.Utf8(text);
        nuint applied;
        var d = default(RmDetail);
        int st;
        fixed (byte* p = b)
        {
            st = yaml
                ? Native.RmAgnSettingsApplyYaml(block, p, Text.Length(text), &applied, &d)
                : Native.RmAgnSettingsApplyEnvText(block, p, Text.Length(text), &applied, &d);
        }

        Check(st, d);
        return (int)applied;
    }

    /// <summary>The value and the standard deviation of one setting.</summary>
    public Measured Get(string key)
    {
        var b = Text.Utf8(key);
        RmMeasured m;
        var d = default(RmDetail);
        int st;
        fixed (byte* p = b)
        {
            st = Native.RmAgnSettingsGet(block, p, Text.Length(key), &m, &d);
        }

        Check(st, d);
        return new Measured(m.Value, m.StdDev);
    }

    /// <summary>Sets one setting with a standard deviation.</summary>
    public void Set(string key, double value, double stdDev = 0.0)
    {
        var b = Text.Utf8(key);
        var d = default(RmDetail);
        int st;
        fixed (byte* p = b)
        {
            st = Native.RmAgnSettingsSet(block, p, Text.Length(key), value, stdDev, &d);
        }

        Check(st, d);
    }

    /// <summary>Writes the settings as YAML text.</summary>
    public string ToYaml()
    {
        var d = default(RmDetail);
        nuint needed;
        byte probe;
        Check(Native.RmAgnSettingsYaml(block, &probe, 0, &needed, &d), d, allowSmall: true);
        var buf = new byte[(int)needed + 1];
        fixed (byte* p = buf)
        {
            Check(Native.RmAgnSettingsYaml(block, (byte*)p, (nuint)buf.Length, &needed, &d), d);
        }

        return Encoding.UTF8.GetString(buf, 0, (int)needed);
    }

    /// <summary>The description of each setting: key, unit, citation, locator and text.</summary>
    public static IReadOnlyList<SettingInfo> Describe()
    {
        var d = default(RmDetail);
        nuint n;
        Check(Native.RmAgnSettingsInfoCount(&n, &d), d);
        var list = new List<SettingInfo>();
        for (nuint i = 0; i < n; i++)
        {
            RmSettingInfo r;
            Check(Native.RmAgnSettingsInfo(i, &r, &d), d);
            list.Add(new SettingInfo(Text.Static(r.Key, r.KeyLen)!, Text.Static(r.Unit, r.UnitLen)!,
                Text.Static(r.Citation, r.CitationLen)!, Text.Static(r.Locator, r.LocatorLen)!,
                Text.Static(r.Text, r.TextLen)!, r.Exact != 0));
        }

        return list;
    }

    public void Dispose()
    {
        if (block is not null)
        {
            NativeMemory.AlignedFree(block);
            block = null;
        }

        GC.SuppressFinalize(this);
    }

    private static void Check(int status, RmDetail d, bool allowSmall = false)
    {
        if (status != 0 && !(allowSmall && status == 5))
        {
            throw AgnException.From(status, d);
        }
    }

    ~Settings() => Dispose();
}
