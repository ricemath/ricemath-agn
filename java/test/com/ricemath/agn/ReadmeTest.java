package com.ricemath.agn;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** The examples of java/README.md run, and their output is the output on the page. */
public final class ReadmeTest {
    private ReadmeTest() {
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when an example cannot run
     */
    public static void main(String[] args) throws Exception {
        String text = Check.read(Check.root().resolve("java/README.md"));
        Check.ok(text.startsWith("<!-- user-page -->"), "the page has no mark");
        Matcher m = Pattern.compile("```java\n(.*?)```\n\n```output\n(.*?)```", Pattern.DOTALL).matcher(text);
        int count = 0;
        while (m.find()) {
            count++;
            Path dir = Files.createTempDirectory("rmj-example");
            Path source = dir.resolve("Example.java");
            Files.writeString(source, m.group(1), StandardCharsets.UTF_8);
            String java = ProcessHandle.current().info().command().orElse("java");
            ProcessBuilder builder = new ProcessBuilder(java, "--enable-native-access=ALL-UNNAMED",
                    "-cp",
                    System.getProperty("java.class.path"), source.toString());
            String library = System.getProperty("ricemath.agn.library");
            if (library != null) {
                builder.command().add(2, "-Dricemath.agn.library=" + library);
            }
            builder.environment().keySet().removeIf(k -> k.startsWith("RICEMATH_"));
            builder.redirectError(ProcessBuilder.Redirect.INHERIT);
            Process process = builder.start();
            String out = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
            Check.ok(process.waitFor() == 0, "example " + count + " failed");
            Check.ok(out.equals(m.group(2)), "example " + count + " output:\n" + out + "want:\n" + m.group(2));
            cleanup(dir);
        }
        Check.ok(count >= 3, "the page has " + count + " examples");
        Check.finish("ReadmeTest");
    }

    private static void cleanup(Path dir) throws IOException {
        Files.delete(dir.resolve("Example.java"));
        Files.delete(dir);
    }
}
