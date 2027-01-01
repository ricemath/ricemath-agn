package com.ricemath.agn;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Each function of the C header is in java/, or java/README.md names it with a reason. */
public final class CoverageTest {
    private static final String[] SUFFIXES = {"_with", "_u", "_propagate", "_budget", "_batch"};

    private CoverageTest() {
    }

    /** The names of the functions of the header, without the prefix rm_agn_. */
    static List<String> names(String header) {
        List<String> names = new ArrayList<>();
        Matcher m = Pattern.compile("int32_t rm_agn_(\\w+)\\(").matcher(header);
        while (m.find()) {
            names.add(m.group(1));
        }
        return names;
    }

    /** The functions of the header that neither the sources nor the README cover. */
    static List<String> missing(String header, String sources, String settingsSource, String readme) {
        List<String> names = names(header);
        if (names.isEmpty()) {
            throw new IllegalStateException("no function found in the C header");
        }
        List<String> missing = new ArrayList<>();
        for (String name : names) {
            if (name.startsWith("settings_")) {
                if (!settingsSource.contains("\"" + name + "\"") && !named(readme, name)) {
                    missing.add(name);
                }
                continue;
            }
            String suffix = "";
            for (String s : SUFFIXES) {
                if (name.endsWith(s) && names.contains(name.substring(0, name.length() - s.length()))) {
                    suffix = s;
                }
            }
            if (suffix.equals("_with") || (suffix.equals("_budget") || suffix.equals("_batch")) && declared(sources, name)) {
                continue; // an overload of the base method, or the budget method itself
            }
            if (suffix.equals("_with") || suffix.equals("_budget") || suffix.equals("_batch")) {
                if (suffix.equals("_with") || !named(readme, name)) {
                    if (!suffix.equals("_with")) {
                        missing.add(name);
                    }
                }
                continue;
            }
            if (!declared(sources, name) && !named(readme, name)) {
                missing.add(name);
            }
        }
        return missing;
    }

    private static boolean declared(String sources, String name) {
        return Pattern.compile("public static [\\w.\\[\\]]+ " + Pattern.quote(name) + "\\(").matcher(sources).find();
    }

    /** True when a line of the README names the function with the word "reason:" and a real reason. */
    private static boolean named(String readme, String name) {
        for (String line : readme.split("\n")) {
            int at = line.indexOf("reason:");
            if (line.contains("`" + name + "`") && at >= 0) {
                String reason = line.substring(at + 7).strip();
                return reason.length() >= 15 && !reason.toLowerCase(java.util.Locale.ROOT).contains("not written yet");
            }
        }
        return false;
    }

    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Path root = Check.root();
        String header = Check.read(root.resolve("capi/include/ricemath_agn.h"));
        String sources = Check.read(root.resolve("java/generated/com/ricemath/agn/Agn.java")) + "\n"
                + Check.read(root.resolve("java/src/com/ricemath/agn/AgnArrays.java"));
        String settings = Check.read(root.resolve("java/src/com/ricemath/agn/Settings.java"));
        String readme = Check.read(root.resolve("java/README.md"));
        List<String> missing = missing(header, sources, settings, readme);
        Check.ok(missing.isEmpty(), "not in java/ and not named in java/README.md with a reason: " + missing);

        // A copy of the sources without one function: the test must fail and name the function.
        String first = names(header).stream().filter(n -> !n.startsWith("settings_")
                && declared(sources, n)).findFirst().orElseThrow();
        String without = sources.replace(first + "(", first + "_removed(");
        List<String> after = missing(header, without, settings, readme);
        Check.ok(after.contains(first), "the coverage test does not name the removed function " + first);
        // A reason that says "not written yet" does not count.
        String bad = readme + "\n- `" + first + "`: reason: not written yet in this version\n";
        Check.ok(missing(header, without, settings, bad).contains(first), "a weak reason was accepted");
        for (String batch : names(header).stream().filter(n -> n.endsWith("_batch")).toList()) {
            String removed = sources.replace(batch + "(", batch + "_removed(");
            Check.ok(missing(header, removed, settings, readme).contains(batch),
                    "coverage did not detect the removed batch " + batch);
        }
        Check.finish("CoverageTest");
    }
}
