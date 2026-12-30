using System;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Ricemath.Agn;

internal static class Library
{
    [ModuleInitializer]
    internal static void Init() =>
        NativeLibrary.SetDllImportResolver(typeof(Library).Assembly, Resolve);

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != "ricemath_agn_capi")
        {
            return IntPtr.Zero;
        }

        var dir = Environment.GetEnvironmentVariable("RICEMATH_AGN_CAPI_DIR");
        var file = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "ricemath_agn_capi.dll"
            : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "libricemath_agn_capi.dylib"
            : "libricemath_agn_capi.so";
        foreach (var d in new[] { dir, AppContext.BaseDirectory })
        {
            if (!string.IsNullOrEmpty(d) && NativeLibrary.TryLoad(Path.Combine(d, file), out var h))
            {
                return h;
            }
        }

        return IntPtr.Zero;
    }
}
