package com.ricemath.agn;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;

/** Replays spec/config_cases.tsv and tests the sources of the settings. */
public final class ConfigTest {
    private ConfigTest() {
    }

    private static String unescape(String text) {
        return text.replace("\\n", "\n").replace("\\r", "\r").replace("\\t", "\t");
    }

    private static void checks(Settings s, String checks, String id) {
        if (checks.isBlank()) {
            return;
        }
        for (String pair : checks.split(";")) {
            String[] kv = pair.split("=", 2);
            String[] vs = kv[1].strip().split(" ");
            Measured got = s.get(kv[0]);
            Check.close(got.value(), Double.parseDouble(vs[0]), 1e-14, id + " " + kv[0]);
            Check.close(got.stdDev(), Double.parseDouble(vs[1]), 1e-14, id + " " + kv[0] + " sd");
        }
    }

    private static int cases(Path root) {
        int count = 0;
        for (String line : Check.read(root.resolve("spec/config_cases.tsv")).split("\n")) {
            if (line.startsWith("#") || line.isBlank()) {
                continue;
            }
            String[] f = line.split("\t", -1);
            Settings s = new Settings();
            String text = unescape(f[2]);
            String[] want = f[3].split(" ");
            try {
                long applied = f[1].equals("yaml") ? s.applyYaml(text) : s.applyEnvText(text);
                Check.ok(want[0].equals("ok") && applied == Long.parseLong(want[1]), f[0] + ": applied " + applied
                        + ", want " + f[3]);
            } catch (AgnException e) {
                Check.ok(want[0].equals("error") && e.kind().equals(want[1]) && e.line() == Integer.parseInt(want[2]),
                        f[0] + ": error " + e.kind() + " line " + e.line() + ", want " + f[3]);
            }
            checks(s, f.length > 4 ? f[4] : "", f[0]);
            count++;
        }
        return count;
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws IOException when a file cannot be written
     */
    public static void main(String[] args) throws IOException {
        Path root = Check.root();
        Check.ok(cases(root) > 20, "too few cases");

        Path dir = Files.createTempDirectory("rmj");
        Path file = dir.resolve("ricemath.yml");
        Files.writeString(file, "agn:\n  constants.speed_of_light: 3e8\n");
        Check.close(Settings.fromFile(file).get("constants.speed_of_light").value(), 3e8, 1e-15, "from file");
        Settings env = Settings.fromEnv(Map.of("RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT", "3e8", "OTHER", "1"));
        Check.close(env.get("constants.speed_of_light").value(), 3e8, 1e-15, "from environment");
        Check.ok(env.describe().contains("constants = codata2022_iau2015"), "describe: " + env.describe());
        Check.ok(env.describe().contains("source: environment variable RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT"),
                "describe source");
        Files.delete(file);
        Files.delete(dir);

        Settings a = new Settings();
        Settings b = a.copy();
        b.set("constants.gravitational_constant", 6.7e-11, 1e-14);
        Check.ok(!a.equals(b), "the copy is independent");
        Settings c = new Settings();
        c.applyYaml(b.yaml());
        Check.ok(c.equals(b), "the YAML text of the settings gives the same settings");
        double plain = Agn.eddington_ratio(1e45, 1e8);
        Settings custom = new Settings();
        custom.set("constants.speed_of_light", 3e8);
        Settings.setDefault(custom);
        Check.ok(Agn.eddington_ratio(1e45, 1e8) == Agn.eddington_ratio(1e45, 1e8, custom), "default settings");
        Settings.setDefault(new Settings());
        Check.ok(Agn.eddington_ratio(1e45, 1e8) == plain, "default settings back");
        try {
            a.set("constants.gravity", 1.0);
            Check.ok(false, "unknown key accepted");
        } catch (AgnException e) {
            Check.ok(e.kind().equals("UnknownKey"), e.kind());
        }
        Check.finish("ConfigTest");
    }
}
