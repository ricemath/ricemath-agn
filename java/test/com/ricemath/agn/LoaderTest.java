package com.ricemath.agn;

/** Checks platform aliases, explicit overrides, and missing-resource diagnostics. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Runs the loader checks.
     * @param args optional "missing" mode for an unsupported platform
     */
    public static void main(String[] args) {
        if (args.length > 0) {
            try {
                NativeLibrary.open();
                throw new AssertionError("unsupported platform was accepted");
            } catch (IllegalStateException error) {
                Check.ok(error.getMessage().contains("linux-unsupported"), "platform missing from error");
                Check.ok(error.getMessage().contains("ricemath.agn.library"), "property missing from error");
            }
        } else {
            for (String os : new String[] {"Linux", "Mac OS X", "Darwin", "Windows 11"}) {
                String normalized = os.equals("Linux") ? "linux" : os.startsWith("Windows") ? "windows" : "macos";
                for (String arch : new String[] {"amd64", "x86_64", "arm64", "aarch64"}) {
                    String cpu = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64" : "aarch64";
                    Check.ok(NativeLibrary.platform(os, arch).equals(normalized + "-" + cpu), os + " " + arch);
                }
            }
            Check.ok(Agn.eddington_ratio(1, 1) > 0, "loaded library is callable");
        }
        Check.finish("LoaderTest");
    }
}
