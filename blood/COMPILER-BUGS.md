# Blood compiler faults found while porting ricemath-spectral-core

This file records suspected compiler faults for the Blood developers.
No fault is recorded yet for the modules `error` and `complex`.

## Outline of a fault section

Each suspected fault gets a section with these parts:

- The smallest complete reproducer in a code block.
- The `package.blood` of the reproducer.
- The exact commands.
- The output of `blood --version`.
- The operating system and its version, and the processor architecture.
- The expected output and the actual output, with full messages.
- The workaround.
- Notes on useful experiments.

## Language limit: a failing program prints a failure line after its last output line

Not a compiler fault. The replay program `check.main` must end with a failure and a last line
that starts `ERROR: the Blood functions and the table`. Its package has no `ffi`, so it cannot
provide `std.os.Libc` and cannot call `std.os.exit`. It writes the `ERROR:` line to standard
output and then raises `std.Malformed` from `main`. The exit code is 1. The runtime then writes
`blood failure: std.Malformed` to standard error. With standard error joined to standard output,
that line comes after the `ERROR:` line; the `ERROR:` line is the last line of standard output.

Small program, `package.blood` is `Package { name: "app" entry: "app.main" caps: [.Stdio] }`:

```blood
namespace app
pub fn main() fails { std.sys.IoError, std.Malformed } {
    provide { std.sys.Host } {
        std.sys.Stdio.write_out("ERROR: x\n")?
        fail std.Malformed { at: 0 }
    }
}
```

Command: `blood build app.main -o out && ./out`. Expected: exit 1 and no later line. Actual: the
line `blood failure: std.Malformed` on standard error. Workaround: read only standard output.
