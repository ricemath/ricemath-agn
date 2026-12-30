package com.ricemath.agn;

import java.lang.foreign.AddressLayout;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.StructLayout;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * The call engine over the C library. It holds no formula: it passes numbers to the C library.
 * Each call has its own memory arena, so calls from many threads do not meet.
 */
@SuppressWarnings("restricted")
final class Native {
    private static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    private static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    private static final ValueLayout.OfLong L = ValueLayout.JAVA_LONG;
    private static final AddressLayout TEXT = ValueLayout.ADDRESS.withTargetLayout(
            MemoryLayout.sequenceLayout(Integer.MAX_VALUE, ValueLayout.JAVA_BYTE));

    static final StructLayout MEASURED = MemoryLayout.structLayout(D, D);
    static final StructLayout UNCERTAIN = MemoryLayout.structLayout(D, D, I, MemoryLayout.paddingLayout(4), TEXT, L);
    static final StructLayout BUDGET = MemoryLayout.structLayout(D, D, D, D, D, I, MemoryLayout.paddingLayout(4),
            TEXT, L);
    static final StructLayout DETAIL = MemoryLayout.structLayout(I, MemoryLayout.paddingLayout(4), TEXT, L, TEXT, L,
            I, I, I, MemoryLayout.paddingLayout(4));

    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LOOKUP = open();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {
    }

    private static SymbolLookup open() {
        List<Path> tried = new ArrayList<>();
        String property = System.getProperty("ricemath.agn.library");
        String variable = System.getenv("RMJ_LIBRARY");
        if (property != null) {
            tried.add(Path.of(property));
        } else if (variable != null) {
            tried.add(Path.of(variable));
        } else {
            String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
            String file = os.contains("win") ? "ricemath_agn_capi.dll"
                    : os.contains("mac") ? "libricemath_agn_capi.dylib" : "libricemath_agn_capi.so";
            for (String profile : new String[] {"release", "debug"}) {
                tried.add(Path.of("target", profile, file));
            }
            tried.add(Path.of(file));
        }
        for (Path path : tried) {
            if (Files.isRegularFile(path)) {
                return SymbolLookup.libraryLookup(path.toAbsolutePath(), Arena.global());
            }
        }
        throw new IllegalStateException("ricemath agn: the C library was not found; looked in " + tried
                + "; set -Dricemath.agn.library=PATH");
    }

    static MethodHandle handle(String symbol, FunctionDescriptor descriptor) {
        return HANDLES.computeIfAbsent(symbol + descriptor, key -> LINKER.downcallHandle(
                LOOKUP.find("rm_agn_" + symbol).orElseThrow(() -> new IllegalStateException("no symbol " + symbol)),
                descriptor));
    }

    /** The arguments of one call: the layouts and the values, in order. */
    static final class Args {
        final List<MemoryLayout> layouts = new ArrayList<>();
        final List<Object> values = new ArrayList<>();
        final Arena arena;

        Args(Arena arena) {
            this.arena = arena;
        }

        Args add(MemoryLayout layout, Object value) {
            layouts.add(layout);
            values.add(value);
            return this;
        }

        Args settings(Settings settings) {
            return add(ValueLayout.ADDRESS, (settings == null ? Settings.defaults() : settings).segment());
        }

        Args text(String text) {
            byte[] bytes = text.getBytes(StandardCharsets.UTF_8);
            MemorySegment segment = arena.allocate(Math.max(1, bytes.length));
            MemorySegment.copy(bytes, 0, segment, ValueLayout.JAVA_BYTE, 0, bytes.length);
            add(ValueLayout.ADDRESS, segment);
            return add(ValueLayout.JAVA_LONG, (long) bytes.length);
        }

        Args measured(Measured m) {
            MemorySegment segment = arena.allocate(MEASURED);
            segment.set(D, 0, m.value());
            segment.set(D, 8, m.stdDev());
            return add(MEASURED, segment);
        }

        Args doubles(double[] values) {
            MemorySegment segment = arena.allocate(Math.max(8L, 8L * values.length), 8);
            MemorySegment.copy(values, 0, segment, D, 0, values.length);
            return add(ValueLayout.ADDRESS, segment);
        }

        MemorySegment out(MemoryLayout layout) {
            MemorySegment segment = arena.allocate(layout);
            add(ValueLayout.ADDRESS, segment);
            return segment;
        }

        /** Adds the detail record, calls the symbol and raises the error of a status other than 0. */
        void call(String symbol) {
            MemorySegment detail = out(DETAIL);
            FunctionDescriptor descriptor = FunctionDescriptor.of(I, layouts.toArray(new MemoryLayout[0]));
            int status;
            try {
                status = (int) handle(symbol, descriptor).invokeWithArguments(values);
            } catch (RuntimeException | Error e) {
                throw e;
            } catch (Throwable e) {
                throw new IllegalStateException(e);
            }
            if (status != 0) {
                throw error(status, detail, null);
            }
        }
    }

    static String read(MemorySegment record, long pointerOffset, long lengthOffset) {
        MemorySegment pointer = record.get(TEXT, pointerOffset);
        long length = record.get(L, lengthOffset);
        if (pointer.address() == 0 || length == 0) {
            return "";
        }
        return new String(pointer.asSlice(0, length).toArray(ValueLayout.JAVA_BYTE), StandardCharsets.UTF_8);
    }

    private static final Map<Integer, String> KINDS = Map.ofEntries(Map.entry(1, "NullPointer"),
            Map.entry(2, "Internal"), Map.entry(3, "BadUtf8"), Map.entry(4, "Misaligned"),
            Map.entry(5, "BufferTooSmall"), Map.entry(6, "Length"), Map.entry(10, "OutOfRange"),
            Map.entry(11, "NotFinite"), Map.entry(20, "BadStdDev"), Map.entry(21, "BadCorrelation"),
            Map.entry(22, "Unavailable"), Map.entry(30, "UnknownKey"), Map.entry(31, "UnknownSet"),
            Map.entry(32, "BadNumber"), Map.entry(33, "OutOfRange"), Map.entry(34, "NegativeStdDev"),
            Map.entry(35, "BadSyntax"), Map.entry(36, "TooDeep"), Map.entry(37, "DuplicateKey"),
            Map.entry(38, "DuplicateSection"), Map.entry(39, "NotSupported"));

    static AgnException error(int status, MemorySegment detail, String sourceText) {
        String argument = read(detail, 8, 16);
        String reason = read(detail, 24, 32);
        int line = detail.get(I, 40);
        if (argument.isEmpty() && sourceText != null) {
            int start = detail.get(I, 44);
            int end = detail.get(I, 48);
            byte[] bytes = sourceText.getBytes(StandardCharsets.UTF_8);
            if (end > start && end <= bytes.length) {
                argument = new String(bytes, start, end - start, StandardCharsets.UTF_8);
            }
        }
        return new AgnException(status, KINDS.getOrDefault(status, "Status" + status), argument, reason, line);
    }

    static Caution caution(MemorySegment record, long kindOffset) {
        WarningKind kind = WarningKind.values()[record.get(I, kindOffset)];
        if (kind == WarningKind.NONE) {
            return null;
        }
        return new Caution(kind, read(record, kindOffset + 8, kindOffset + 16));
    }

    // -- the forms of a function: used by the generated class Agn ------------------------------

    private static Args head(Arena arena, boolean hasSettings, Settings settings, String setKey) {
        Args args = new Args(arena);
        if (hasSettings) {
            args.settings(settings);
        }
        if (setKey != null) {
            args.text(setKey);
        }
        return args;
    }

    private static void values(Args args, String kinds, Object[] values, boolean measured) {
        for (int i = 0; i < kinds.length(); i++) {
            if (kinds.charAt(i) == 'd') {
                double v = (Double) values[i];
                if (measured) {
                    args.measured(Measured.exact(v));
                } else {
                    args.add(D, v);
                }
            } else if (values[i] instanceof Measured m) {
                args.measured(m);
            } else {
                args.add(I, ((Number) values[i]).intValue());
            }
        }
    }

    /** The plain form. {@code kinds} has one letter for each argument: d double, i int32. */
    static Object plain(String name, boolean with, Settings settings, String setKey, String kinds, Object[] values,
            boolean integerResult) {
        try (Arena arena = Arena.ofConfined()) {
            Args args = head(arena, with, settings, setKey);
            for (int i = 0; i < kinds.length(); i++) {
                if (kinds.charAt(i) == 'd') {
                    args.add(D, ((Number) values[i]).doubleValue());
                } else {
                    args.add(I, ((Number) values[i]).intValue());
                }
            }
            MemorySegment out = args.out(MemoryLayout.sequenceLayout(1, D));
            args.call(name + (with ? "_with" : ""));
            if (integerResult) {
                return out.get(I, 0);
            }
            return out.get(D, 0);
        }
    }

    /** The form with uncertain numbers: each double argument is a {@link Measured}. */
    static Uncertain uncertain(String name, boolean with, Settings settings, String setKey, String kinds,
            Object[] values) {
        try (Arena arena = Arena.ofConfined()) {
            Args args = head(arena, with, settings, setKey);
            measuredValues(args, kinds, values);
            MemorySegment out = args.out(UNCERTAIN);
            args.call(name + "_u");
            return new Uncertain(out.get(D, 0), out.get(D, 8), caution(out, 16));
        }
    }

    /** The form with the budget of the uncertainty. */
    static Budget budget(String name, boolean with, Settings settings, String setKey, String kinds,
            Object[] values) {
        try (Arena arena = Arena.ofConfined()) {
            Args args = head(arena, with, settings, setKey);
            measuredValues(args, kinds, values);
            MemorySegment out = args.out(BUDGET);
            args.call(name + "_budget");
            return new Budget(out.get(D, 0), out.get(D, 8), out.get(D, 16), out.get(D, 24), out.get(D, 32),
                    caution(out, 40));
        }
    }

    private static void measuredValues(Args args, String kinds, Object[] values) {
        for (int i = 0; i < kinds.length(); i++) {
            if (kinds.charAt(i) == 'd') {
                Object v = values[i];
                args.measured(v instanceof Measured m ? m : Measured.exact(((Number) v).doubleValue()));
            } else {
                args.add(I, ((Number) values[i]).intValue());
            }
        }
    }

    /** The form with a correlation matrix (n x n, rows). Uses the numbers of the double arguments. */
    static Uncertain propagate(String name, boolean with, Settings settings, String setKey, String kinds,
            Object[] values, double[][] correlation) {
        int n = 0;
        for (int i = 0; i < kinds.length(); i++) {
            n += kinds.charAt(i) == 'd' ? 1 : 0;
        }
        if (correlation.length != n) {
            throw new IllegalArgumentException("correlation must be a " + n + " x " + n + " matrix");
        }
        double[] nominal = new double[n];
        double[] spread = new double[n];
        double[] flat = new double[n * n];
        int k = 0;
        for (int i = 0; i < kinds.length(); i++) {
            if (kinds.charAt(i) == 'd') {
                Object v = values[i];
                Measured m = v instanceof Measured mm ? mm : Measured.exact(((Number) v).doubleValue());
                nominal[k] = m.value();
                spread[k] = m.stdDev();
                if (correlation[k].length != n) {
                    throw new IllegalArgumentException("correlation must be a " + n + " x " + n + " matrix");
                }
                System.arraycopy(correlation[k], 0, flat, k * n, n);
                k++;
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            Args args = head(arena, with, settings, setKey);
            for (int i = 0; i < kinds.length(); i++) {
                if (kinds.charAt(i) != 'd') {
                    args.add(I, ((Number) values[i]).intValue());
                }
            }
            args.doubles(nominal).doubles(spread).doubles(flat);
            MemorySegment out = args.out(UNCERTAIN);
            args.out(MemoryLayout.sequenceLayout(Math.max(1, n), D));
            args.call(name + "_propagate");
            return new Uncertain(out.get(D, 0), out.get(D, 8), caution(out, 16));
        }
    }
}
