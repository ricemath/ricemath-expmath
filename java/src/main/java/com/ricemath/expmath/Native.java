package com.ricemath.expmath;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.concurrent.ConcurrentHashMap;

/** Private ABI operations; no call storage survives an invocation. */
final class Native {
    static final Linker LINKER = Linker.nativeLinker();
    static final MemoryLayout SIZE = LINKER.canonicalLayouts().get("size_t");
    static final MemoryLayout DETAIL = MemoryLayout.structLayout(
        ValueLayout.JAVA_INT, ValueLayout.JAVA_INT,
        ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG,
        ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE,
        MemoryLayout.sequenceLayout(32, ValueLayout.JAVA_BYTE),
        MemoryLayout.sequenceLayout(128, ValueLayout.JAVA_BYTE));
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {}

    // FFM requires native access; layouts and pointer lifetimes are checked here.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_expmath_capi");
        String property = System.getProperty("ricemath.expmath.lib");
        String env = System.getenv("RICEMATH_EXPMATH_LIB");
        Throwable cause = null;
        for (String candidate : new String[] {property, env}) {
            if (candidate == null || candidate.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(candidate).toAbsolutePath(), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { cause = e; }
        }
        String platform = platform();
        for (String resource : new String[] {"/native/" + platform + "/" + filename, "/native/" + filename}) {
            try {
                SymbolLookup lookup = bundled(resource, filename);
                if (lookup != null) return lookup;
            } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) { cause = e; }
        }
        try {
            System.loadLibrary("ricemath_expmath_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError e) { cause = e; }
        UnsatisfiedLinkError failure = new UnsatisfiedLinkError(
            "Cannot load " + filename + " for platform " + platform + "; set -Dricemath.expmath.lib=/path/to/" + filename
            + " or RICEMATH_EXPMATH_LIB (also searched jar resources and java.library.path)");
        failure.initCause(cause);
        throw failure;
    }

    private static String platform() {
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        if (os.startsWith("linux")) os = "linux";
        else if (os.startsWith("mac") || os.equals("darwin")) os = "macos";
        else if (os.startsWith("windows")) os = "windows";
        else os = os.replaceAll("[^a-z0-9]", "");
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64", "x64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch.replaceAll("[^a-z0-9_]", "");
        };
        return os + "-" + arch;
    }

    // Closing the lookup arena before deleting also releases the DLL on Windows.
    @SuppressWarnings("restricted")
    private static SymbolLookup bundled(String resource, String filename) throws IOException {
        try (InputStream input = Native.class.getResourceAsStream(resource)) {
            if (input == null) return null;
            Path directory = Files.createTempDirectory("ricemath-expmath-");
            Path library = directory.resolve(filename);
            Arena arena = Arena.ofShared();
            boolean loaded = false;
            try {
                Files.copy(input, library);
                SymbolLookup lookup = SymbolLookup.libraryLookup(library, arena);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    try { arena.close(); }
                    finally {
                        try { Files.deleteIfExists(library); Files.deleteIfExists(directory); }
                        catch (IOException ignored) { /* Shutdown cannot report an I/O error to the caller. */ }
                    }
                }, "ricemath-expmath-cleanup"));
                loaded = true;
                return lookup;
            } finally {
                if (!loaded) {
                    arena.close();
                    Files.deleteIfExists(library);
                    Files.deleteIfExists(directory);
                }
            }
        }
    }

    static Object size(long value) {
        if (value < 0 || (SIZE.byteSize() == 4 && value > Integer.MAX_VALUE)) {
            throw new IllegalArgumentException("size_t out of range: " + value);
        }
        if (SIZE.byteSize() == 4) return Integer.valueOf((int) value);
        return Long.valueOf(value);
    }
    static long readSize(MemorySegment segment) {
        return SIZE.byteSize() == 8 ? segment.get(ValueLayout.JAVA_LONG, 0)
            : Integer.toUnsignedLong(segment.get(ValueLayout.JAVA_INT, 0));
    }
    static int u32(long value) {
        if (value < 0 || value > 0xffff_ffffL) throw new IllegalArgumentException("uint32 out of range: " + value);
        return (int) value;
    }
    static int pairCount(long[] out) {
        if (out.length % 2 != 0) throw new IllegalArgumentException("out must hold interleaved x,y pairs");
        return out.length / 2;
    }
    // FFM requires native access; layouts and pointer lifetimes are checked here.
    @SuppressWarnings("restricted")
    private static Object invoke(String name, MemoryLayout result, MemoryLayout[] args, Object... values) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            LIBRARY.find(key).orElseThrow(() -> new UnsatisfiedLinkError("Missing C symbol " + key)),
            FunctionDescriptor.of(result, args)));
        try { return handle.invokeWithArguments(values); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException("Native invocation failed: " + name, e); }
    }
    static int call(String name, MemoryLayout[] args, Object... values) {
        return (int) invoke(name, ValueLayout.JAVA_INT, args, values);
    }
    static ExpmathException.Kind kind(int code) {
        int kind = call("rm_expmath_error_kind", new MemoryLayout[] {ValueLayout.JAVA_INT}, code);
        return switch (kind) {
            case 0 -> ExpmathException.Kind.OK;
            case 1 -> ExpmathException.Kind.INVALID_INPUT;
            case 2 -> ExpmathException.Kind.NO_VALUE;
            case 3 -> ExpmathException.Kind.NULL_POINTER;
            case 4 -> ExpmathException.Kind.PANIC;
            default -> ExpmathException.Kind.UNKNOWN_ERROR;
        };
    }
    // FFM requires native access; layouts and pointer lifetimes are checked here.
    @SuppressWarnings("restricted")
    static String kindName(int code) {
        return ((MemorySegment) invoke("rm_expmath_error_kind_name", ValueLayout.ADDRESS,
            new MemoryLayout[] {ValueLayout.JAVA_INT}, code)).reinterpret(32).getString(0);
    }
    // FFM requires native access; layouts and pointer lifetimes are checked here.
    @SuppressWarnings("restricted")
    static String version() {
        return ((MemorySegment) invoke("rm_expmath_version", ValueLayout.ADDRESS,
            new MemoryLayout[0])).reinterpret(128).getString(0);
    }
    static void check(int code, MemorySegment d) {
        if (code == 0) return;
        throw new ExpmathException(code, d.get(ValueLayout.JAVA_INT, 4),
            d.get(ValueLayout.JAVA_LONG, 8), d.get(ValueLayout.JAVA_LONG, 16),
            d.get(ValueLayout.JAVA_LONG, 24), d.get(ValueLayout.JAVA_DOUBLE, 32),
            d.get(ValueLayout.JAVA_DOUBLE, 40), d.asSlice(48, 32).getString(0),
            d.asSlice(80, 128).getString(0));
    }
    static MemorySegment array(Arena arena, long[] values) {
        java.util.Objects.requireNonNull(values, "array");
        MemorySegment segment = arena.allocate(ValueLayout.JAVA_LONG, Math.max(1, values.length));
        MemorySegment.copy(values, 0, segment, ValueLayout.JAVA_LONG, 0, values.length);
        return segment;
    }
    static void copy(MemorySegment segment, long[] values) {
        MemorySegment.copy(segment, ValueLayout.JAVA_LONG, 0, values, 0, values.length);
    }
    static MemorySegment array(Arena arena, double[] values) {
        java.util.Objects.requireNonNull(values, "array");
        MemorySegment segment = arena.allocate(ValueLayout.JAVA_DOUBLE, Math.max(1, values.length));
        MemorySegment.copy(values, 0, segment, ValueLayout.JAVA_DOUBLE, 0, values.length);
        return segment;
    }
    static void copy(MemorySegment segment, double[] values) {
        MemorySegment.copy(segment, ValueLayout.JAVA_DOUBLE, 0, values, 0, values.length);
    }
    static MemorySegment array(Arena arena, float[] values) {
        java.util.Objects.requireNonNull(values, "array");
        MemorySegment segment = arena.allocate(ValueLayout.JAVA_FLOAT, Math.max(1, values.length));
        MemorySegment.copy(values, 0, segment, ValueLayout.JAVA_FLOAT, 0, values.length);
        return segment;
    }
    static void copy(MemorySegment segment, float[] values) {
        MemorySegment.copy(segment, ValueLayout.JAVA_FLOAT, 0, values, 0, values.length);
    }
}
