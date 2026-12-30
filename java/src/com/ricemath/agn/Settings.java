package com.ricemath.agn;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.concurrent.atomic.AtomicReference;

/**
 * All settings of the library: the constants of the papers with their standard deviations and the chosen
 * calibration sets. Java opens files and reads the environment. The C library parses the text.
 * Do not change one object from two threads at the same time.
 */
public final class Settings {
    private static final String PREFIX = "RICEMATH_AGN_";
    private static final long SIZE;
    private static final long ALIGN;
    private static final AtomicReference<Settings> DEFAULT = new AtomicReference<>();

    static {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args size = new Native.Args(arena);
            MemorySegment outSize = size.out(MemoryLayout.sequenceLayout(1, ValueLayout.JAVA_LONG));
            size.call("settings_size");
            SIZE = outSize.get(ValueLayout.JAVA_LONG, 0);
            Native.Args align = new Native.Args(arena);
            MemorySegment outAlign = align.out(MemoryLayout.sequenceLayout(1, ValueLayout.JAVA_LONG));
            align.call("settings_align");
            ALIGN = outAlign.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    private final MemorySegment block;
    private final Map<String, String> origin = new TreeMap<>();

    /** Makes the default settings. */
    public Settings() {
        block = Arena.ofAuto().allocate(SIZE, ALIGN);
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            args.add(ValueLayout.ADDRESS, block);
            args.call("settings_default");
        }
    }

    MemorySegment segment() {
        return block;
    }

    /**
     * The settings that a call uses when it has no settings argument.
     *
     * @return the settings of the process (the built-in defaults until {@link #setDefault} is called)
     */
    public static Settings defaults() {
        Settings current = DEFAULT.get();
        if (current == null) {
            DEFAULT.compareAndSet(null, new Settings());
            current = DEFAULT.get();
        }
        return current;
    }

    /**
     * Sets the settings that a call uses when it has no settings argument. The method keeps a copy.
     *
     * @param settings the new settings of the process
     */
    public static void setDefault(Settings settings) {
        DEFAULT.set(settings.copy());
    }

    /**
     * Reads a file in the format of the library (section {@code agn}).
     *
     * @param path the file
     * @return the settings
     * @throws IOException when the file cannot be read
     */
    public static Settings fromFile(Path path) throws IOException {
        Settings result = new Settings();
        result.applyYaml(Files.readString(path, StandardCharsets.UTF_8), path.toString());
        return result;
    }

    /**
     * Reads the variables {@code RICEMATH_AGN_*} of a map.
     *
     * @param environ the variables
     * @return the settings
     */
    public static Settings fromEnv(Map<String, String> environ) {
        Settings result = new Settings();
        result.applyEnviron(environ);
        return result;
    }

    /**
     * Reads the variables {@code RICEMATH_AGN_*} of the environment of the process.
     *
     * @return the settings
     */
    public static Settings fromEnv() {
        return fromEnv(System.getenv());
    }

    /**
     * Reads the text of a {@code .env} file.
     *
     * @param path the file
     * @return the settings
     * @throws IOException when the file cannot be read
     */
    public static Settings fromEnvFile(Path path) throws IOException {
        Settings result = new Settings();
        result.applyEnvText(Files.readString(path, StandardCharsets.UTF_8), path.toString());
        return result;
    }

    private long applyText(String symbol, String text, String file) {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            args.add(ValueLayout.ADDRESS, block).text(text);
            MemorySegment out = args.out(MemoryLayout.sequenceLayout(1, ValueLayout.JAVA_LONG));
            callWithText(args, symbol, text, file);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    private static void callWithText(Native.Args args, String symbol, String text, String file) {
        try {
            args.call(symbol);
        } catch (AgnException e) {
            throw refine(e, text, file);
        }
    }

    private static AgnException refine(AgnException e, String text, String file) {
        if (!e.argument().isEmpty() || e.line() == 0 || text == null) {
            return e;
        }
        String[] lines = text.split("\r?\n", -1);
        String key = e.line() <= lines.length ? lines[e.line() - 1].strip().split("[:=]", 2)[0].strip() : "";
        return new AgnException(e.status(), e.kind(), key, e.reason(), e.line());
    }

    /**
     * Applies the text of a YAML config (section {@code agn}).
     *
     * @param text the text
     * @return the number of lines applied; nothing changes on error
     */
    public long applyYaml(String text) {
        return applyYaml(text, null);
    }

    /**
     * Applies the text of a YAML config that came from a file.
     *
     * @param text the text
     * @param file the name of the file, or null
     * @return the number of lines applied
     */
    public long applyYaml(String text, String file) {
        long applied = applyText("settings_apply_yaml", text, file);
        note(text, file, true);
        return applied;
    }

    /**
     * Applies the text of a {@code .env} file.
     *
     * @param text the text
     * @return the number of lines applied; nothing changes on error
     */
    public long applyEnvText(String text) {
        return applyEnvText(text, null);
    }

    /**
     * Applies the text of a {@code .env} file.
     *
     * @param text the text
     * @param file the name of the file, or null
     * @return the number of lines applied
     */
    public long applyEnvText(String text, String file) {
        long applied = applyText("settings_apply_env_text", text, file);
        note(text, file, false);
        return applied;
    }

    /**
     * Applies each variable {@code RICEMATH_AGN_*} of a map, in sorted order.
     *
     * @param environ the variables
     * @return the number of variables applied
     */
    public int applyEnviron(Map<String, String> environ) {
        int count = 0;
        List<String> names = new ArrayList<>();
        for (String name : environ.keySet()) {
            if (name.startsWith(PREFIX)) {
                names.add(name);
            }
        }
        names.sort(null);
        for (String name : names) {
            try (Arena arena = Arena.ofConfined()) {
                Native.Args args = new Native.Args(arena);
                args.add(ValueLayout.ADDRESS, block).text(name).text(environ.get(name));
                MemorySegment out = args.out(MemoryLayout.sequenceLayout(1, ValueLayout.JAVA_INT));
                callWithText(args, "settings_apply_env_var", name + "=" + environ.get(name), null);
                if (out.get(ValueLayout.JAVA_INT, 0) != 0) {
                    count++;
                    origin.put(top(name.substring(PREFIX.length()).toLowerCase(java.util.Locale.ROOT)
                            .replace("__", ".")), "environment variable " + name);
                }
            }
        }
        return count;
    }

    private static String top(String key) {
        String first = key.split("\\.", 2)[0];
        return first.endsWith("_sd") ? first.substring(0, first.length() - 3) : first;
    }

    private void note(String text, String file, boolean yaml) {
        String where = file != null ? file : (yaml ? "YAML text" : ".env text");
        int number = 0;
        for (String raw : text.split("\r?\n", -1)) {
            number++;
            String body = raw.split("#", 2)[0].stripTrailing();
            if (body.isBlank()) {
                continue;
            }
            String name = (yaml ? body.strip().split(":", 2)[0] : body.strip().split("=", 2)[0]).strip();
            if (yaml) {
                int indent = body.length() - body.stripLeading().length();
                if (indent <= 2 && !(indent == 0 && name.equals("agn"))) {
                    origin.put(top(name), where + ":" + number);
                }
            } else if (name.startsWith(PREFIX)) {
                origin.put(top(name.substring(PREFIX.length()).toLowerCase(java.util.Locale.ROOT)
                        .replace("__", ".")), where + ":" + number);
            }
        }
    }

    /**
     * Reads a number setting with its standard deviation. A key {@code name_sd} gives the standard deviation
     * of {@code name} as the value.
     *
     * @param key the key, for example {@code constants.speed_of_light}
     * @return the value and the standard deviation
     */
    public Measured get(String key) {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            args.add(ValueLayout.ADDRESS, block).text(key);
            MemorySegment out = args.out(Native.MEASURED);
            args.call("settings_get");
            return new Measured(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /**
     * Sets a number setting.
     *
     * @param key the key
     * @param value the value
     * @param stdDev the standard deviation
     */
    public void set(String key, double value, double stdDev) {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            args.add(ValueLayout.ADDRESS, block).text(key).add(ValueLayout.JAVA_DOUBLE, value)
                    .add(ValueLayout.JAVA_DOUBLE, stdDev);
            args.call("settings_set");
        }
        origin.put(top(key), "program set()");
    }

    /**
     * Sets a number setting with standard deviation 0.
     *
     * @param key the key
     * @param value the value
     */
    public void set(String key, double value) {
        set(key, value, 0.0);
    }

    /**
     * Sets a number setting to an exact fraction.
     *
     * @param key the key
     * @param numerator the numerator
     * @param denominator the denominator
     */
    public void setFraction(String key, long numerator, long denominator) {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            args.add(ValueLayout.ADDRESS, block).text(key).add(ValueLayout.JAVA_LONG, numerator)
                    .add(ValueLayout.JAVA_LONG, denominator);
            args.call("settings_set_fraction");
        }
        origin.put(top(key), "program set()");
    }

    /**
     * Selects a named calibration set or constant set for a field.
     *
     * @param key the key
     * @param setKey the name of the set
     */
    public void setNamed(String key, String setKey) {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            args.add(ValueLayout.ADDRESS, block).text(key).text(setKey);
            args.call("settings_set_named");
        }
        origin.put(top(key), "program set()");
    }

    /**
     * Checks that the settings are valid.
     *
     * @throws AgnException when a value is out of range
     */
    public void validate() {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            args.add(ValueLayout.ADDRESS, block);
            args.call("settings_validate");
        }
    }

    /**
     * Writes the settings as YAML text that {@link #applyYaml} reads.
     *
     * @return the text
     */
    public String yaml() {
        long capacity = 1L << 14;
        while (true) {
            try (Arena arena = Arena.ofConfined()) {
                Native.Args args = new Native.Args(arena);
                MemorySegment buffer = arena.allocate(capacity);
                args.add(ValueLayout.ADDRESS, block).add(ValueLayout.ADDRESS, buffer)
                        .add(ValueLayout.JAVA_LONG, capacity);
                MemorySegment needed = args.out(MemoryLayout.sequenceLayout(1, ValueLayout.JAVA_LONG));
                try {
                    args.call("settings_yaml");
                } catch (AgnException e) {
                    if (e.status() == 5) {
                        capacity = needed.get(ValueLayout.JAVA_LONG, 0);
                        continue;
                    }
                    throw e;
                }
                long length = 0;
                while (length < capacity && buffer.get(ValueLayout.JAVA_BYTE, length) != 0) {
                    length++;
                }
                return new String(buffer.asSlice(0, length).toArray(ValueLayout.JAVA_BYTE), StandardCharsets.UTF_8);
            }
        }
    }

    /**
     * The fingerprint of the settings (FNV-1a 64 bit of the YAML text).
     *
     * @return the fingerprint
     */
    public long fingerprint() {
        try (Arena arena = Arena.ofConfined()) {
            Native.Args args = new Native.Args(arena);
            args.add(ValueLayout.ADDRESS, block);
            MemorySegment out = args.out(MemoryLayout.sequenceLayout(1, ValueLayout.JAVA_LONG));
            args.call("settings_fingerprint");
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Makes an independent copy.
     *
     * @return the copy
     */
    public Settings copy() {
        Settings other = new Settings();
        MemorySegment.copy(block, 0, other.block, 0, SIZE);
        other.origin.putAll(origin);
        return other;
    }

    private String valueText(String key) {
        try {
            Measured m = get(key);
            return m.stdDev() != 0 ? m.value() + " +/- " + m.stdDev() : String.valueOf(m.value());
        } catch (AgnException e) {
            String name = setName(key);
            if (name == null) {
                throw e;
            }
            return name;
        }
    }

    private String setName(String key) {
        String[] lines = yaml().split("\n");
        for (int i = 1; i < lines.length; i++) {
            String body = lines[i].split("#", 2)[0].stripTrailing();
            if (body.startsWith("  " + key + ": ")) {
                return body.split(": ", 2)[1].strip();
            }
            if (body.strip().equals(key + ":") && i + 1 < lines.length && lines[i + 1].strip().startsWith("set: ")) {
                return lines[i + 1].split("#", 2)[0].strip().substring(4).strip();
            }
        }
        return null;
    }

    /**
     * Describes each setting: value, standard deviation, unit, citation and where the value came from
     * (default, file and line, environment variable or program).
     *
     * @return the text, one line for each setting
     */
    public String describe() {
        StringBuilder text = new StringBuilder();
        try (Arena arena = Arena.ofConfined()) {
            Native.Args countArgs = new Native.Args(arena);
            MemorySegment count = countArgs.out(MemoryLayout.sequenceLayout(1, ValueLayout.JAVA_LONG));
            countArgs.call("settings_info_count");
            for (long index = 0; index < count.get(ValueLayout.JAVA_LONG, 0); index++) {
                Native.Args args = new Native.Args(arena);
                args.add(ValueLayout.JAVA_LONG, index);
                MemorySegment info = args.out(MemoryLayout.sequenceLayout(11, ValueLayout.JAVA_LONG));
                args.call("settings_info");
                String key = Native.read(info, 0, 8);
                String unit = Native.read(info, 16, 24);
                String citation = Native.read(info, 32, 40);
                String locator = Native.read(info, 48, 56);
                text.append(key).append(" = ").append(valueText(key)).append(unit.equals("-") ? "" : " " + unit)
                        .append("; ").append(citation)
                        .append(locator.isEmpty() || locator.equals("-") ? "" : " (" + locator + ")")
                        .append("; source: ").append(origin.containsKey(key) ? origin.get(key) : "default")
                        .append('\n');
            }
        }
        return text.toString();
    }

    @Override
    public String toString() {
        return "Settings(fingerprint=" + Long.toHexString(fingerprint()) + ")";
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Settings s && s.fingerprint() == fingerprint();
    }

    @Override
    public int hashCode() {
        return Long.hashCode(fingerprint());
    }
}
