package com.ricemath.agn;

import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.DirectoryStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Replays the reference data of tests/data in place, at the relative tolerance 1e-12 of the other languages. */
public final class ReplayTest {
    private ReplayTest() {
    }

    static List<Path> files(Path root) throws IOException {
        List<Path> files = new ArrayList<>();
        try (DirectoryStream<Path> stream = Files.newDirectoryStream(root.resolve("tests/data"), "*.tsv")) {
            stream.forEach(files::add);
        }
        files.sort(null);
        return files;
    }

    private static int column(String[] header, String... names) {
        for (String name : names) {
            for (int i = 0; i < header.length; i++) {
                if (header[i].equals(name)) {
                    return i;
                }
            }
        }
        return -1;
    }

    /** Runs one row; returns false when the row is not for a plain function of all doubles. */
    static boolean row(String[] f, int fc, int sc, int ac, int vc, String where) throws ReflectiveOperationException {
        String[] parts = f[ac].split(";");
        double[] args = new double[parts.length];
        try {
            for (int i = 0; i < parts.length; i++) {
                args[i] = Double.parseDouble(parts[i]);
            }
        } catch (NumberFormatException e) {
            return false;
        }
        for (Method m : Check.plain()) {
            boolean keyed = m.getParameterCount() > 0 && m.getParameterTypes()[0] == String.class;
            int n = m.getParameterCount() - (keyed ? 1 : 0);
            if (!m.getName().equals(f[fc]) || n != args.length) {
                continue;
            }
            String key = f[sc];
            if (keyed == key.equals("-")) {
                continue;
            }
            Object got;
            try {
                got = Check.call(m, key, args);
            } catch (AgnException e) {
                if (keyed && e.kind().equals("UnknownSet")) {
                    return false; // the column "set" of this row is not a calibration set key
                }
                throw e;
            }
            Check.close((Double) got, Double.parseDouble(f[vc]), 1e-12, where + " " + f[fc]);
            return true;
        }
        return false;
    }

    /** Replays every file; returns the number of rows replayed. */
    static int replay(Path root) throws IOException, ReflectiveOperationException {
        int replayed = 0;
        for (Path file : files(root)) {
            String[] lines = Check.read(file).split("\n");
            String[] header = lines[0].split("\t");
            int fc = column(header, "function");
            int sc = column(header, "set");
            int ac = column(header, "args", "inputs", "arguments");
            int vc = column(header, "value");
            if (fc < 0 || ac < 0 || vc < 0 || sc < 0) {
                continue;
            }
            int before = replayed;
            for (int i = 1; i < lines.length; i++) {
                String[] f = lines[i].split("\t", -1);
                if (f.length > vc && row(f, fc, sc, ac, vc, file.getFileName() + ":" + (i + 1))) {
                    replayed++;
                }
            }
            Check.ok(replayed > before, file.getFileName() + ": no row replayed");
        }
        return replayed;
    }

    /**
     * Runs the test.
     *
     * @param args optional root containing tests/data
     * @throws Exception on an unexpected error
     */
    public static void main(String[] args) throws Exception {
        int replayed = replay(args.length == 0 ? Check.root() : Path.of(args[0]));
        Check.ok(replayed > 100, "only " + replayed + " rows replayed");
        System.out.println("rows replayed: " + replayed);
        BatchTest.run(args.length == 0 ? Check.root() : Path.of(args[0]));
        Check.finish("ReplayTest");
    }
}
