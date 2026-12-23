using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Expmath;

[InlineArray(32)]
internal struct Field32
{
    private byte first;
}

[InlineArray(128)]
internal struct Reason128
{
    private byte first;
}

/// <summary>The error detail record of the C library.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Field32 Field;
    public Reason128 Reason;
}

internal static partial class Native
{
    internal const string Lib = "ricemath_expmath_capi";
    internal const string Variable = "RICEMATH_EXPMATH_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    private static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return Lib + ".dll";
        }

        return OperatingSystem.IsMacOS() ? "lib" + Lib + ".dylib" : "lib" + Lib + ".so";
    }

    private static string PortableRid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string cpu = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + cpu;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return IntPtr.Zero;
        }

        string file = FileName();
        string? chosen = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(chosen))
        {
            if (NativeLibrary.TryLoad(chosen, out IntPtr handle))
            {
                return handle;
            }

            throw new DllNotFoundException("cannot load " + chosen + " named by " + Variable
                + "; the expected file name is " + file);
        }

        foreach (string rid in new[] { PortableRid(), RuntimeInformation.RuntimeIdentifier })
        {
            string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", file);
            if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr own))
            {
                return own;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException("the C library " + file + " was not found; set " + Variable
            + " to the full path of " + file);
    }

    [LibraryImport(Lib, EntryPoint = "rm_expmath_version")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial IntPtr VersionPointer();
}
