package com.ricemath.agn;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;

/** Loads an explicit library or the native resource bundled with the jar. */
@SuppressWarnings("restricted")
final class NativeLibrary {
    private NativeLibrary() {
    }

    static String platform(String osName, String architecture) {
        String os = osName.toLowerCase(Locale.ROOT);
        os = os.contains("mac") || os.contains("darwin") ? "macos"
                : os.startsWith("windows") ? "windows" : os.equals("linux") ? "linux" : os;
        String arch = architecture.toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    static SymbolLookup open() {
        String property = System.getProperty("ricemath.agn.library");
        String variable = System.getenv("RMJ_LIBRARY");
        String explicit = property != null ? property : variable;
        if (explicit != null) {
            return SymbolLookup.libraryLookup(Path.of(explicit).toAbsolutePath(), Arena.global());
        }
        String platform = platform(System.getProperty("os.name"), System.getProperty("os.arch"));
        String file = platform.startsWith("windows-") ? "ricemath_agn_capi.dll"
                : platform.startsWith("macos-") ? "libricemath_agn_capi.dylib" : "libricemath_agn_capi.so";
        String resource = "/native/" + platform + "/" + file;
        String message = "ricemath agn: no usable bundled C library for " + platform
                + "; set -Dricemath.agn.library=PATH or RMJ_LIBRARY";
        try (InputStream input = NativeLibrary.class.getResourceAsStream(resource)) {
            if (input == null) {
                throw new IllegalStateException(message);
            }
            Path directory = Files.createTempDirectory("ricemath-agn-");
            Path library = directory.resolve(file);
            // Register in this order: the VM deletes files before their parent directories.
            directory.toFile().deleteOnExit();
            library.toFile().deleteOnExit();
            Arena arena = Arena.ofShared();
            try {
                Files.copy(input, library);
                SymbolLookup lookup = SymbolLookup.libraryLookup(library, arena);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> cleanup(arena, library, directory),
                        "ricemath-agn-native-cleanup"));
                return lookup;
            } catch (IOException | RuntimeException | Error error) {
                cleanup(arena, library, directory);
                throw error;
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
            throw new IllegalStateException(message, error);
        }
    }

    private static void cleanup(Arena arena, Path library, Path directory) {
        arena.close();
        try {
            Files.deleteIfExists(library);
            Files.deleteIfExists(directory);
        } catch (IOException error) {
            // The VM also retries through deleteOnExit (for example after a Windows file lock).
        }
    }
}
