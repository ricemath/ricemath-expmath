package com.ricemath.expmath;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;

/** Offline contracts for Maven metadata and platform resources. */
public final class PackagingTest {
    private PackagingTest() {}

    private static void require(boolean value, String message) {
        if (!value) throw new AssertionError(message);
    }

    /** Given a POM, when parsed, then Central metadata and the Cargo version agree. */
    private static void pom() throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        var root = factory.newDocumentBuilder().parse(Path.of("java/pom.xml").toFile()).getDocumentElement();
        var xpath = javax.xml.xpath.XPathFactory.newInstance().newXPath();
        var fields = java.util.Map.of(
            "groupId", "com.ricemath", "artifactId", "ricemath-expmath", "url", "https://ricemath.com",
            "licenses/license[1]/name", "MIT", "licenses/license[2]/name", "Apache-2.0");
        for (var field : fields.entrySet()) {
            require(xpath.evaluate(field.getKey(), root).equals(field.getValue()), "POM " + field.getKey());
        }
        for (String field : List.of("name", "description", "developers/developer/id", "developers/developer/name",
            "scm/connection", "scm/developerConnection", "scm/url",
            "licenses/license[1]/url", "licenses/license[2]/url")) {
            require(!xpath.evaluate(field, root).isBlank(), "missing POM " + field);
        }
        var version = java.util.regex.Pattern.compile("(?m)^version = \"([^\"]+)\"")
            .matcher(Files.readString(Path.of("Cargo.toml")));
        require(version.find() && xpath.evaluate("version", root).equals(version.group(1)), "Cargo/POM version mismatch");
        require(root.getElementsByTagName("dependency").getLength() == 0, "Java dependency added");
        String text = Files.readString(Path.of("java/pom.xml"));
        require(text.contains("maven-source-plugin") && text.contains("maven-javadoc-plugin"), "source/javadoc jars missing");
        System.out.println("Java Maven metadata passed");
    }

    /** Given an absent platform, when loading, then diagnostics name it and the override property. */
    private static void missing() {
        // Initialize the JDK linker before changing the platform used by our loader.
        java.lang.foreign.Linker.nativeLinker();
        System.setProperty("os.name", "Unbundled OS");
        System.setProperty("os.arch", "unbundled_cpu");
        try {
            Expmath.version();
            throw new AssertionError("unbundled platform loaded");
        } catch (UnsatisfiedLinkError error) {
            require(error.getMessage().contains("unbundledos-unbundled_cpu")
                && error.getMessage().contains("ricemath.expmath.lib"), "platform diagnostic: " + error);
        }
        System.out.println("Java missing platform passed");
    }

    /** Given supported OS and CPU aliases, when normalized, then resource folder names agree. */
    private static void aliases() throws Exception {
        var method = Native.class.getDeclaredMethod("platform");
        method.setAccessible(true);
        String originalOs = System.getProperty("os.name");
        String originalArch = System.getProperty("os.arch");
        try {
            for (String[] os : new String[][] {
                {"Linux", "linux"}, {"Mac OS X", "macos"}, {"macOS", "macos"},
                {"Darwin", "macos"}, {"Windows 11", "windows"}, {"Unbundled OS", "unbundledos"}
            }) {
                for (String[] cpu : new String[][] {
                    {"amd64", "x86_64"}, {"x86_64", "x86_64"}, {"x64", "x86_64"},
                    {"aarch64", "aarch64"}, {"arm64", "aarch64"}, {"unbundled_cpu", "unbundled_cpu"}
                }) {
                    System.setProperty("os.name", os[0]);
                    System.setProperty("os.arch", cpu[0]);
                    require(method.invoke(null).equals(os[1] + "-" + cpu[1]), "platform alias: " + os[0] + " " + cpu[0]);
                }
            }
        } finally {
            System.setProperty("os.name", originalOs);
            System.setProperty("os.arch", originalArch);
        }
    }

    /** Given a bundled library, when its process exits, then extracted files are removed. */
    private static void cleanup() throws Exception {
        Path temporary = Files.createTempDirectory("expmath-packaging-test-");
        try {
            for (String mode : List.of("--load", "--missing")) {
                var command = new ArrayList<>(List.of(
                    Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                    "--enable-native-access=ALL-UNNAMED", "-Djava.io.tmpdir=" + temporary,
                    "-Djava.library.path=", "-cp", System.getProperty("java.class.path"),
                    PackagingTest.class.getName(), mode));
                var builder = new ProcessBuilder(command).redirectErrorStream(true);
                for (String key : List.of("RICEMATH_EXPMATH_LIB", "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH")) {
                    builder.environment().remove(key);
                }
                var process = builder.start();
                if (!process.waitFor(15, TimeUnit.SECONDS)) {
                    process.destroyForcibly();
                    throw new AssertionError("packaging child timed out");
                }
                String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
                require(process.exitValue() == 0, mode + ": " + output);
                System.out.print(output);
                try (var paths = Files.list(temporary)) {
                    require(paths.findAny().isEmpty(), "extracted library survived process exit");
                }
            }
        } finally {
            Files.delete(temporary);
        }
        System.out.println("Java jar cleanup passed");
    }

    /** Run the packaging contracts.
     * @param args child mode, or none for all contracts
     * @throws Exception if a contract fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            if (args[0].equals("--pom")) pom();
            else if (args[0].equals("--missing")) missing();
            else {
                require(!Expmath.version().isBlank(), "bundled version");
                require(Expmath.class.getProtectionDomain().getCodeSource().getLocation().getPath().endsWith(".jar"), "API was not loaded from the jar");
                aliases();
                try (var paths = Files.list(Path.of(System.getProperty("java.io.tmpdir")))) {
                    Path directory = paths.filter(path -> path.getFileName().toString().startsWith("ricemath-expmath-")).findFirst().orElseThrow();
                    if (Files.getFileStore(directory).supportsFileAttributeView("posix")) {
                        var permissions = Files.getPosixFilePermissions(directory);
                        require(permissions.stream().allMatch(permission -> permission.name().startsWith("OWNER_")), "extraction directory is not private");
                    }
                }
            }
            return;
        }
        pom(); cleanup();
    }
}
