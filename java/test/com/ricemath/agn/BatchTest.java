package com.ricemath.agn;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Replay generated reference rows through every C batch binding, including its settings overload. */
public final class BatchTest {
    private static final Set<String> BATCHES = Set.of(
            "bolometric_lf_per_dex_mpc3_batch", "bolometric_luminosity_continuum_erg_s_batch",
            "double_power_law_per_dex_batch", "double_power_law_per_mag_batch", "eddington_ratio_batch",
            "nii_class_batch", "oi_class_batch", "sii_class_batch", "single_epoch_log_mass_msun_batch",
            "virial_log_mass_msun_batch");

    private BatchTest() {
    }

    private static Object input(Class<?> type, String text, int count) {
        if (type == double[].class) {
            double[] values = new double[count];
            Arrays.fill(values, Double.parseDouble(text));
            return values;
        }
        if (type == double.class) {
            return Double.parseDouble(text);
        }
        if (type == Line.class) {
            return switch (text) {
                case "BroadLine::HBeta" -> Line.HBETA;
                case "BroadLine::HAlpha" -> Line.HALPHA;
                case "BroadLine::MgII" -> Line.MGII;
                case "BroadLine::CIV" -> Line.CIV;
                default -> throw new IllegalArgumentException(text);
            };
        }
        if (type == Band.class) {
            return switch (text) {
                case "ContinuumBand::Angstrom5100" -> Band.B5100;
                case "ContinuumBand::Angstrom3000" -> Band.B3000;
                case "ContinuumBand::Angstrom1350" -> Band.B1350;
                default -> throw new IllegalArgumentException(text);
            };
        }
        if (type == String.class && text.equals("&Settings::DEFAULT.virial_hbeta")) {
            String yaml = new Settings().yaml();
            String block = yaml.substring(yaml.indexOf("  virial_hbeta:"));
            return block.lines().map(String::strip).filter(s -> s.startsWith("set:"))
                    .findFirst().orElseThrow().substring(4).strip().split("\\s")[0];
        }
        throw new IllegalArgumentException(type + " " + text);
    }

    private static void invoke(Method method, List<Object> values) throws ReflectiveOperationException {
        try {
            method.invoke(null, values.toArray());
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException cause) {
                throw cause;
            }
            throw e;
        }
    }

    private static void replay(Method method, String[] fields, String expected) throws ReflectiveOperationException {
        Class<?>[] types = method.getParameterTypes();
        boolean settings = types[types.length - 1] == Settings.class;
        int outputIndex = types.length - (settings ? 2 : 1);
        boolean classes = types[outputIndex] == AgnClass[].class;
        // Given oracle inputs, when a batch runs, then all rows match the oracle and scalar calls bit for bit.
        List<Object> values = new ArrayList<>();
        List<Object> scalar = new ArrayList<>();
        Class<?>[] scalarTypes = new Class<?>[outputIndex + (settings ? 1 : 0)];
        for (int i = 0; i < outputIndex; i++) {
            Object value = input(types[i], fields[i], 3);
            values.add(value);
            scalar.add(value instanceof double[] array ? array[0] : value);
            scalarTypes[i] = types[i] == double[].class ? double.class : types[i];
        }
        Object output = classes ? new AgnClass[3] : new double[3];
        values.add(output);
        if (settings) {
            Settings custom = new Settings();
            values.add(custom);
            scalar.add(custom);
            scalarTypes[scalarTypes.length - 1] = Settings.class;
        }
        invoke(method, values);
        if (settings) {
            values.set(values.size() - 1, null);
            invoke(method, values);
        }
        Method plain = Agn.class.getMethod(method.getName().replace("_batch", ""), scalarTypes);
        Object single = plain.invoke(null, scalar.toArray());
        for (int i = 0; i < 3; i++) {
            if (classes) {
                AgnClass value = ((AgnClass[]) output)[i];
                Check.ok(value == single && value.name().replace("_", "").equalsIgnoreCase(expected),
                        method.getName() + " class replay");
            } else {
                double value = ((double[]) output)[i];
                Check.close(value, Double.parseDouble(expected), 1e-12, method.getName());
                Check.ok(Double.doubleToLongBits(value) == Double.doubleToLongBits((Double) single),
                        method.getName() + " scalar bits");
            }
        }
        if (classes) {
            double[] x = (double[]) values.get(0);
            AgnClass expectedClass = ((AgnClass[]) output)[0];
            x[1] = Double.NaN;
            try {
                invoke(method, values);
                Check.ok(false, method.getName() + " did not throw for NaN");
            } catch (AgnException e) {
                Check.ok(e.failedIndex() == 1, method.getName() + " first failed class row");
            }
            AgnClass[] got = (AgnClass[]) output;
            Check.ok(got[0] == expectedClass && got[1] == AgnClass.NONE && got[2] == expectedClass,
                    method.getName() + " preserves valid classifications");
        }
        // Given matching empty arrays, when called, then the batch succeeds without reading any row.
        for (int i = 0; i < outputIndex; i++) {
            if (types[i] == double[].class) {
                values.set(i, new double[0]);
            }
        }
        values.set(outputIndex, classes ? new AgnClass[0] : new double[0]);
        invoke(method, values);
        // Given mismatched arrays, when called, then Java rejects them before entering C.
        values.set(outputIndex, classes ? new AgnClass[1] : new double[1]);
        try {
            invoke(method, values);
            Check.ok(false, method.getName() + " accepted unequal lengths");
        } catch (IllegalArgumentException expectedLength) {
            Check.ok(true, "length rejected");
        }
    }

    private static void errors(double luminosity, double mass) {
        double[] input = {luminosity, -luminosity, luminosity, Double.NaN};
        double[] masses = {mass, mass, mass, mass};
        double[] out = new double[input.length];
        // Given invalid rows between valid rows, when called, then outputs survive and the first index is reported.
        try {
            Agn.eddington_ratio_batch(input, masses, out);
            Check.ok(false, "batch did not throw");
        } catch (AgnException e) {
            Check.ok(e.failedIndex() == 1 && e.kind().equals("OutOfRange"), "first row error");
        }
        Check.ok(Double.isNaN(out[1]) && Double.isNaN(out[3]), "bad numeric rows are NaN");
        Check.ok(out[0] == Agn.eddington_ratio(luminosity, mass) && out[2] == out[0], "good rows survive");
        AgnClass[] classified = new AgnClass[input.length];
        double[] x = new double[input.length];
        Arrays.fill(x, Double.NaN);
        try {
            Agn.nii_class_batch(x, masses, classified);
            Check.ok(false, "class batch did not throw");
        } catch (AgnException e) {
            Check.ok(e.failedIndex() == 0, "first class error: " + e.failedIndex() + " " + e.kind());
        }
        Check.ok(Arrays.stream(classified).allMatch(c -> c == AgnClass.NONE), "bad class rows are NONE");
        Settings changed = new Settings();
        changed.set("electron_mean_molecular_weight", new Settings().get("electron_mean_molecular_weight").value() * 2);
        double[] untouched = out.clone();
        try {
            Agn.virial_log_mass_msun_batch("unknown_batch_test_set", masses, masses, untouched);
            Check.ok(false, "unknown virial set accepted");
        } catch (AgnException e) {
            Check.ok(e.failedIndex() == -1 && e.kind().equals("UnknownSet"), "global error has no row index");
        }
        Check.ok(Arrays.equals(untouched, out), "global error preserves output");
        try {
            Agn.virial_log_mass_msun_batch(null, masses, masses, untouched);
            Check.ok(false, "null virial key accepted");
        } catch (NullPointerException expectedNull) {
            Check.ok(true, "null key rejected before native call");
        }
        double[] custom = new double[1];
        Agn.eddington_ratio_batch(new double[] {luminosity}, new double[] {mass}, custom, changed);
        Check.ok(custom[0] == Agn.eddington_ratio(luminosity, mass, changed)
                && custom[0] != out[0], "explicit settings reach native batch");
    }

    static void run(Path root) throws ReflectiveOperationException {
        Set<String> covered = new HashSet<>();
        double[] errorInputs = null;
        for (String row : Check.read(root.resolve("tests/data/plain_api.tsv")).split("\n")) {
            String[] cells = row.split("\t");
            String call = cells[0];
            int open = call.indexOf('(');
            String name = call.substring(0, open) + "_batch";
            if (!BATCHES.contains(name) || !cells[1].startsWith("Ok(")) {
                continue;
            }
            String[] fields = call.substring(open + 1, call.length() - 1).split(", ");
            String expected = cells[1].substring(3, cells[1].length() - 1);
            for (Method method : Agn.class.getMethods()) {
                if (method.getName().equals(name)) {
                    replay(method, fields, expected);
                    covered.add(name);
                }
            }
            if (name.equals("eddington_ratio_batch")) {
                errorInputs = new double[] {Double.parseDouble(fields[0]), Double.parseDouble(fields[1])};
            }
        }
        Check.ok(covered.equals(BATCHES), "all ten batches replayed: " + covered);
        if (errorInputs == null) {
            throw new IllegalStateException("no Eddington oracle row");
        }
        errors(errorInputs[0], errorInputs[1]);
        System.out.println("BatchTest: replayed " + covered.size() + " batch functions");
    }
}
