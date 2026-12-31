package com.ricemath.agn;

import java.io.IOException;
import java.nio.file.DirectoryStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermission;

/** Checks platform aliases, explicit overrides, and missing-resource diagnostics. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Runs the loader checks.
     * @param args optional missing-platform or invalid-override mode
     * @throws IOException when temporary directory permissions cannot be read
     */
    public static void main(String[] args) throws IOException {
        if (args.length > 0 && args[0].equals("invalid")) {
            try {
                NativeLibrary.open();
                throw new AssertionError("invalid explicit path fell back to another library");
            } catch (IllegalArgumentException | UnsatisfiedLinkError expected) {
                // An explicit path is authoritative even when a bundled library would work.
            }
        } else if (args.length > 0) {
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
            Path temporary = Path.of(System.getProperty("java.io.tmpdir"));
            if (temporary.getFileSystem().supportedFileAttributeViews().contains("posix")) {
                try (DirectoryStream<Path> stream = Files.newDirectoryStream(temporary, "ricemath-agn-*")) {
                    for (Path directory : stream) {
                        for (PosixFilePermission permission : Files.getPosixFilePermissions(directory)) {
                            Check.ok(permission.name().startsWith("OWNER_"), "temporary folder is not private");
                        }
                    }
                }
            }
        }
        Check.finish("LoaderTest");
    }
}
