package com.ricemath.spectralcore;

/** Checks the platform names and the error for a platform that the jar does not hold. */
public final class PlatformTest {
    private PlatformTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        check(Ffi.platformOf("Linux", "amd64").equals("linux-x86_64"), "linux name");
        check(Ffi.platformOf("Mac OS X", "aarch64").equals("macos-aarch64"), "macos name");
        check(Ffi.platformOf("Windows 11", "amd64").equals("windows-x86_64"), "windows name");
        String text = Ffi.missingPlatformMessage("freebsd-riscv64");
        check(text.contains("freebsd-riscv64"), "message names the platform");
        check(text.contains(Ffi.PROPERTY), "message names the property");
        check(Ffi.fileNameOf("windows-aarch64").equals("ricemath_spectral_core_capi.dll"), "dll name");
        System.out.println("PlatformTest ok");
    }
}
