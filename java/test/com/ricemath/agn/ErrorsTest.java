package com.ricemath.agn;

import java.lang.reflect.Method;
import java.util.ArrayList;
import java.util.List;

/** One invalid input for each function: the caller gets the kind and the argument name, and the process goes on. */
public final class ErrorsTest {
    private ErrorsTest() {
    }

    private static List<String> keys() {
        List<String> keys = new ArrayList<>();
        String[] lines = Check.read(Check.root().resolve("spec/calibrations/shipped.tsv")).split("\n");
        for (int i = 1; i < lines.length; i++) {
            String key = lines[i].split("\t")[0];
            if (!keys.contains(key)) {
                keys.add(key);
            }
        }
        return keys;
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception on an unexpected error
     */
    public static void main(String[] args) throws Exception {
        List<String> keys = keys();
        int tested = 0;
        for (Method m : Check.plain()) {
            boolean keyed = m.getParameterCount() > 0 && m.getParameterTypes()[0] == String.class;
            double[] nan = new double[m.getParameterCount() - (keyed ? 1 : 0)];
            java.util.Arrays.fill(nan, Double.NaN);
            AgnException caught = null;
            for (String key : keyed ? keys : List.of("-")) {
                try {
                    Check.call(m, key, nan);
                    caught = null;
                } catch (AgnException e) {
                    caught = e;
                    if (!e.kind().equals("UnknownSet")) {
                        break;
                    }
                }
            }
            Check.ok(caught != null, m.getName() + ": NaN input was accepted");
            if (caught != null) {
                Check.ok(!caught.kind().isEmpty(), m.getName() + ": no kind");
                Check.ok(caught.kind().equals("UnknownSet") || !caught.argument().isEmpty(),
                        m.getName() + ": no argument name in " + caught.getMessage());
                tested++;
            }
        }
        Check.ok(tested > 20, "only " + tested + " functions tested");
        AgnException e = null;
        try {
            Agn.eddington_ratio(-1.0, 1e8);
        } catch (AgnException caught) {
            e = caught;
        }
        Check.ok(e != null && e.kind().equals("OutOfRange") && e.argument().equals("luminosity_bol_erg_s"),
                "eddington_ratio(-1, 1e8): " + e);
        try {
            Agn.eddington_ratio_u(new Measured(1e45, -1.0), new Measured(1e8, 0.0), null);
            Check.ok(false, "a negative standard deviation was accepted");
        } catch (AgnException caught) {
            Check.ok(caught.kind().equals("BadStdDev"), "kind " + caught.kind());
        }
        Check.ok(Agn.eddington_ratio(1e45, 1e8) > 0, "the process goes on after an error");
        Check.finish("ErrorsTest");
    }
}
