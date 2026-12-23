#!/usr/bin/env bash
# Compiles the Java package with -Xlint:all -Werror, runs the tests and builds the javadoc with no warning.
# Needs a JDK 22 or later (javac, java, javadoc) and the C library built in target/release.
set -euo pipefail
cd "$(dirname "$0")/.."
OUT=target/java
rm -rf "$OUT"
mkdir -p "$OUT/classes" "$OUT/test" "$OUT/doc"
javac --release 22 -Xlint:all -Werror -d "$OUT/classes" $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp "$OUT/classes" -d "$OUT/test" $(find java/src/test/java -name '*.java' | sort)
LIB="$PWD/target/release/libricemath_spectral_core_capi.so"
[ -f "$LIB" ] || LIB="$PWD/target/release/libricemath_spectral_core_capi.dylib"
RUN="java --enable-native-access=ALL-UNNAMED -Dricemath.spectral-core.lib=$LIB -cp $OUT/classes:$OUT/test"
$RUN com.ricemath.spectralcore.ReplayTest tests/fixtures/values.tsv
$RUN com.ricemath.spectralcore.CoverageTest .
DOC=$(javadoc -Xdoclint:all --release 22 -quiet -d "$OUT/doc" -sourcepath java/src/main/java com.ricemath.spectralcore 2>&1) || { echo "$DOC"; exit 1; }
if printf '%s' "$DOC" | grep -qi 'warning'; then echo "$DOC"; exit 1; fi
echo "javadoc ok"
