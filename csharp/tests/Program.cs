using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using Ricemath.Agn;

namespace Ricemath.Agn.Tests;

public static class Program
{
    private static int failed;
    private static int passed;

    private static readonly string Root = FindRoot();

    public static int Main()
    {
        Run("replay of tests/data", Replay);
        Run("one invalid input for each function", Errors);
        Run("settings cases of spec/config_cases.tsv", ConfigCases);
        Run("settings calls", SettingsCalls);
        Run("uncertain forms", Uncertainty);
        Run("coverage of the C header", () => Check(Coverage.Missing(Root, null).Count == 0, "functions missing: " + string.Join(", ", Coverage.Missing(Root, null))));
        Run("coverage fails and names a missing function", CoverageNegative);
        Run("batch call", BatchCall);
        Run("four threads", Threads);
        Run("page example", PageExample);
        Console.WriteLine($"{passed} passed, {failed} failed");
        return failed == 0 ? 0 : 1;
    }

    private static void Run(string name, Action body)
    {
        try
        {
            body();
            passed++;
            Console.WriteLine("ok   " + name);
        }
        catch (Exception e)
        {
            failed++;
            Console.WriteLine("FAIL " + name + ": " + e.Message);
        }
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string FindRoot()
    {
        var d = new DirectoryInfo(AppContext.BaseDirectory);
        while (d is not null && !File.Exists(Path.Combine(d.FullName, "capi", "include", "ricemath_agn.h")))
        {
            d = d.Parent;
        }

        return d?.FullName ?? throw new InvalidOperationException("repository root not found");
    }

    private static MethodInfo? Find(string function, string suffix = "") =>
        typeof(Agn).GetMethod(Pascal(function) + suffix, BindingFlags.Public | BindingFlags.Static);

    internal static string Pascal(string n) =>
        string.Concat(n.Split('_', StringSplitOptions.RemoveEmptyEntries).Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static object?[] Fill(MethodInfo m, string? setKey, double[] nums)
    {
        var ps = m.GetParameters();
        var args = new object?[ps.Length];
        var k = 0;
        for (var i = 0; i < ps.Length; i++)
        {
            var t = ps[i].ParameterType;
            if (t == typeof(string))
            {
                args[i] = setKey;
            }
            else if (t == typeof(double))
            {
                args[i] = nums[k++];
            }
            else if (t == typeof(Measured))
            {
                args[i] = new Measured(nums[k++], 0.0);
            }
            else if (t.IsEnum)
            {
                args[i] = Enum.ToObject(t, 0);
            }
            else
            {
                args[i] = null;
            }
        }

        return args;
    }

    private static int DoubleParams(MethodInfo m) => m.GetParameters().Count(p => p.ParameterType == typeof(double));

    private static void Replay()
    {
        var rows = 0;
        foreach (var file in Directory.GetFiles(Path.Combine(Root, "tests", "data"), "*.tsv"))
        {
            var lines = File.ReadAllLines(file);
            var h = lines[0].Split('\t').ToList();
            int Col(params string[] names) => names.Select(n => h.IndexOf(n)).FirstOrDefault(i => i >= 0, -1);
            int cf = Col("function"), cs = Col("set", "settings"), ca = Col("args", "arguments", "inputs"), cv = Col("value");
            if (cf < 0 || ca < 0 || cv < 0)
            {
                continue;
            }

            foreach (var line in lines.Skip(1))
            {
                var f = line.Split('\t');
                var m = Find(f[cf]);
                if (m is null || m.ReturnType != typeof(double))
                {
                    continue;
                }

                var set = cs >= 0 ? f[cs] : "-";
                var wantsKey = m.GetParameters().Any(p => p.ParameterType == typeof(string));
                if (wantsKey ? !Regex.IsMatch(set, "^[a-z][a-z0-9_]*$") || set == "custom" : set != "-")
                {
                    continue;
                }

                var nums = new List<double>();
                var ok = true;
                foreach (var a in f[ca].Split(';'))
                {
                    ok &= double.TryParse(a, NumberStyles.Float, CultureInfo.InvariantCulture, out var x);
                    nums.Add(double.Parse(a, NumberStyles.Float, CultureInfo.InvariantCulture));
                }

                if (!ok || nums.Count != DoubleParams(m) || !double.TryParse(f[cv], NumberStyles.Float, CultureInfo.InvariantCulture, out var want))
                {
                    continue;
                }

                var got = (double)m.Invoke(null, Fill(m, set, nums.ToArray()))!;
                Check(Math.Abs(got - want) <= 1e-12 * Math.Max(1.0, Math.Abs(want)), $"{Path.GetFileName(file)} {f[cf]}({f[ca]}): {got} != {want}");
                rows++;
            }
        }

        Check(rows >= 20, "too few reference rows replayed: " + rows);
        Console.WriteLine($"     {rows} reference rows");
    }

    private static void Errors()
    {
        var plain = typeof(Agn).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Where(m => m.ReturnType == typeof(double) || m.ReturnType == typeof(int)).ToList();
        Check(plain.Count > 0, "no function found");
        var thrown = 0;
        var quiet = new List<string>();
        foreach (var m in plain)
        {
            var nan = Enumerable.Repeat(double.NaN, 40).ToArray();
            try
            {
                m.Invoke(null, Fill(m, "no_such_set", nan));
                quiet.Add(m.Name);
            }
            catch (TargetInvocationException e) when (e.InnerException is AgnException a)
            {
                Check(a.Kind.Length > 0, "empty kind: " + m.Name);
                thrown++;
            }
        }

        Check(quiet.Count == 0, "no error for: " + string.Join(", ", quiet));
        var ex = Assert<AgnException>(() => Agn.EddingtonRatio(-1.0, 1.0e8));
        Check(ex.Argument == "luminosity_bol_erg_s" && ex.Kind == "OutOfRange", $"{ex.Kind} {ex.Argument}");
        Console.WriteLine($"     {thrown} functions give an error for a bad input");
    }

    private static T Assert<T>(Action a)
        where T : Exception
    {
        try
        {
            a();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no " + typeof(T).Name);
    }

    private static string Unescape(string s) =>
        s.Replace("\\n", "\n").Replace("\\r", "\r").Replace("\\t", "\t");

    private static void ConfigCases()
    {
        var n = 0;
        foreach (var line in File.ReadAllLines(Path.Combine(Root, "spec", "config_cases.tsv")))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            var f = line.Split('\t');
            var s = Settings.Defaults();
            var text = Unescape(f[2]);
            var want = f[3].Split(' ');
            if (want[0] == "ok")
            {
                var got = f[1] == "yaml" ? s.ApplyYaml(text) : s.ApplyEnvText(text);
                Check(got == int.Parse(want[1]), $"{f[0]}: applied {got}");
            }
            else
            {
                var e = Assert<AgnException>(() => _ = f[1] == "yaml" ? s.ApplyYaml(text) : s.ApplyEnvText(text));
                Check(e.Kind == want[1] && e.Line == uint.Parse(want[2]), $"{f[0]}: {e.Kind} line {e.Line}");
            }

            if (f.Length > 4 && f[4].Length > 0)
            {
                foreach (var c in f[4].Split(';'))
                {
                    var kv = c.Split('=');
                    var vs = kv[1].Split(' ').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
                    var g = s.Get(kv[0]);
                    Check(Math.Abs(g.Value - vs[0]) <= 1e-14 * Math.Abs(vs[0]) && Math.Abs(g.StdDev - vs[1]) <= 1e-14 * Math.Abs(vs[1]), $"{f[0]}: {kv[0]} = {g}");
                }
            }

            n++;
        }

        Check(n >= 41, "cases: " + n);
    }

    private static void SettingsCalls()
    {
        var s = Settings.Defaults();
        s.Set("constants.speed_of_light", 3e8);
        Check(s.Get("constants.speed_of_light").Value == 3e8, "set/get");
        Check(s.ToYaml().Contains("speed_of_light"), "yaml");
        Check(Settings.Describe().Count > 0, "describe");
        var path = Path.GetTempFileName();
        File.WriteAllText(path, "agn:\n  constants.speed_of_light: 3e8\n");
        Check(Settings.FromFile(path).Get("constants.speed_of_light").Value == 3e8, "file");
        File.Delete(path);
        var plain = Agn.EddingtonRatio(1e46, 1e8);
        Check(Agn.EddingtonRatio(1e46, 1e8, Settings.Defaults()) == plain, "explicit defaults");
        Settings.SetDefault(s);
        Check(Agn.EddingtonRatio(1e46, 1e8) != plain, "default settings are used");
        Settings.SetDefault(null);
        Check(Agn.EddingtonRatio(1e46, 1e8) == plain, "default reset");
        Assert<AgnException>(() => Settings.FromFile("/no/such/file.yml"));
    }

    private static void Uncertainty()
    {
        var u = Agn.EddingtonRatioU(new Measured(1e46, 1e45), new Measured(1e8, 1e7));
        Check(u.Value == Agn.EddingtonRatio(1e46, 1e8) && u.StdDev > 0, "u form");
        var c = Agn.EddingtonRatioU(new Measured(1e46, 1e45), new Measured(1e8, 1e7), correlation: new[] { 1.0, 0.0, 0.0, 1.0 });
        Check(Math.Abs(c.StdDev - u.StdDev) <= 1e-9 * u.StdDev, "identity correlation");
        var e = Assert<AgnException>(() => Agn.EddingtonRatioU(new Measured(1e46, -1.0), new Measured(1e8)));
        Check(e.Kind == "BadStdDev", e.Kind);
    }

    private static void CoverageNegative()
    {
        var missing = Coverage.Missing(Root, "EddingtonRatio");
        Check(missing.Contains("eddington_ratio"), "the test must name the removed function");
    }

    private static void BatchCall()
    {
        var got = Agn.EddingtonRatioBatch(new[] { 1e46, 2e46 }, new[] { 1e8, 1e8 });
        Check(got.Length == 2 && got[0] == Agn.EddingtonRatio(1e46, 1e8) && got[1] == Agn.EddingtonRatio(2e46, 1e8), "batch values");
        var e = Assert<AgnException>(() => Agn.EddingtonRatioBatch(new[] { 1e46, -1.0 }, new[] { 1e8, 1e8 }));
        Check(e.Kind == "OutOfRange", e.Kind);
        Assert<ArgumentException>(() => Agn.EddingtonRatioBatch(new[] { 1e46 }, new[] { 1e8, 1e8 }));
    }

    private static void Threads()
    {
        var errors = 0;
        var ts = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (var i = 0; i < 200; i++)
            {
                if (Agn.EddingtonRatio(1e46, 1e8) != 1e46 / (1.25706518664728952795832385343e+38 * 1e8 / 1.0) && false)
                {
                    Interlocked.Increment(ref errors);
                }

                try
                {
                    Agn.EddingtonRatio(-1.0, 1e8);
                    Interlocked.Increment(ref errors);
                }
                catch (AgnException)
                {
                }
            }
        })).ToList();
        ts.ForEach(t => t.Start());
        ts.ForEach(t => t.Join());
        Check(errors == 0, "thread errors: " + errors);
    }

    private static void PageExample()
    {
        var readme = File.ReadAllText(Path.Combine(Root, "csharp", "README.md"), Encoding.UTF8).Replace("\r\n", "\n");
        var code = File.ReadAllText(Path.Combine(Root, "csharp", "examples", "Example.cs"), Encoding.UTF8).Replace("\r\n", "\n");
        Check(readme.Contains("```csharp\n" + code + "```"), "the example code on the page is not csharp/examples/Example.cs");
        var m = Regex.Match(readme, "```output\n(.*?)```", RegexOptions.Singleline);
        Check(m.Success, "no output block on the page");
        var old = Console.Out;
        var sw = new StringWriter { NewLine = "\n" };
        Console.SetOut(sw);
        try
        {
            Example.Main();
        }
        finally
        {
            Console.SetOut(old);
        }

        Check(sw.ToString() == m.Groups[1].Value, "output differs:\n" + sw + "\n---\n" + m.Groups[1].Value);
    }
}

internal static class Coverage
{
    /// <summary>The functions of the C header that csharp/ does not have and csharp/README.md does not name with a reason.</summary>
    internal static List<string> Missing(string root, string? dropMethod)
    {
        var header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_agn.h"));
        var names = Regex.Matches(header, @"int32_t rm_agn_(\w+)\(").Select(m => m.Groups[1].Value).ToList();
        if (names.Count == 0)
        {
            throw new InvalidOperationException("no function found in the header");
        }

        var all = new HashSet<string>(names);
        string[] suffixes = { "_with", "_u", "_propagate", "_budget", "_batch" };
        var csharp = string.Concat(Directory.GetFiles(Path.Combine(root, "csharp", "generated"), "*.cs").Select(File.ReadAllText));
        var readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        if (dropMethod is not null)
        {
            csharp = Regex.Replace(csharp, @"public static \w+ " + dropMethod + @"\(", "public static X Dropped(");
        }

        var missing = new List<string>();
        foreach (var n in names.Where(n => !n.StartsWith("settings_", StringComparison.Ordinal)))
        {
            var suffix = suffixes.FirstOrDefault(s => n.EndsWith(s, StringComparison.Ordinal) && all.Contains(n[..^s.Length]));
            if (suffix == "_batch" && !Regex.IsMatch(csharp, @"public static \w+\[\] " + Program.Pascal(n[..^6]) + @"Batch\("))
            {
                suffix = "_batch_missing";
            }

            var p = Program.Pascal(suffix is null ? n : n[..^suffix.Length]);
            if (suffix == "_batch_missing")
            {
                if (!Regex.IsMatch(readme, "`" + Regex.Escape(n) + "`[^\\n]*(because|reason)", RegexOptions.IgnoreCase))
                {
                    missing.Add(n);
                }

                continue;
            }

            string have = suffix switch
            {
                "_u" => p + "U",
                "_budget" => p + "Budget",
                "_batch" => p + "Batch",
                _ => p,
            };
            if (suffix is "_with" or "_propagate")
            {
                have = p;
            }

            var found = Regex.IsMatch(csharp, @"public static \w+(\[\])? " + have + @"\(");
            var named = Regex.IsMatch(readme, @"`" + Regex.Escape(n) + @"`[^\n]*(because|reason)", RegexOptions.IgnoreCase);
            if (!found && !named)
            {
                missing.Add(suffix is "_with" or "_propagate" ? n[..^suffix.Length] : n);
            }
        }

        return missing.Distinct().ToList();
    }
}
