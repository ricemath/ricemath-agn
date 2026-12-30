package com.ricemath.agn;

import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Small helpers of the test programs. A test program has a main method and exits with 1 on a failure. */
final class Check {
    private static int failures;

    private Check() {
    }

    static Path root() {
        String property = System.getProperty("ricemath.root");
        Path path = Path.of(property == null ? "." : property).toAbsolutePath().normalize();
        if (!Files.isRegularFile(path.resolve("capi/include/ricemath_agn.h"))) {
            throw new IllegalStateException("the repository root is not " + path + "; set -Dricemath.root=PATH");
        }
        return path;
    }

    static String read(Path path) {
        try {
            return Files.readString(path, StandardCharsets.UTF_8);
        } catch (IOException e) {
            throw new IllegalStateException(path + ": " + e.getMessage(), e);
        }
    }

    static void ok(boolean condition, String message) {
        if (!condition) {
            failures++;
            System.err.println("FAIL: " + message);
        }
    }

    static void close(double got, double want, double tolerance, String message) {
        double scale = Math.abs(want);
        ok(Math.abs(got - want) <= tolerance * (scale == 0 ? 1 : scale), message + ": got " + got + ", want " + want);
    }

    static void finish(String name) {
        if (failures > 0) {
            System.err.println(name + ": " + failures + " failure(s)");
            System.exit(1);
        }
        System.out.println(name + ": ok");
    }

    /** The plain methods of Agn (no settings argument): name, parameter types all double after an optional String. */
    static List<Method> plain() {
        List<Method> found = new ArrayList<>();
        for (Method m : Agn.class.getMethods()) {
            if (isPlain(m)) {
                found.add(m);
            }
        }
        found.sort((a, b) -> a.getName().compareTo(b.getName()));
        return found;
    }

    static boolean isPlain(Method m) {
        Class<?>[] types = m.getParameterTypes();
        if (m.getName().endsWith("_u") || m.getName().endsWith("_budget") || m.getName().endsWith("_propagate")) {
            return false;
        }
        for (int i = 0; i < types.length; i++) {
            boolean text = i == 0 && types[i] == String.class;
            if (!text && types[i] != double.class) {
                return false;
            }
        }
        return m.getReturnType() == double.class;
    }

    static Object call(Method m, String setKey, double[] args) throws ReflectiveOperationException {
        List<Object> values = new ArrayList<>();
        if (m.getParameterCount() > 0 && m.getParameterTypes()[0] == String.class) {
            values.add(setKey);
        }
        for (double a : args) {
            values.add(a);
        }
        try {
            return m.invoke(null, values.toArray());
        } catch (java.lang.reflect.InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) {
                throw r;
            }
            throw e;
        }
    }
}
