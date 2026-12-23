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

# The jar: classes and the C library of this platform under native/<os>-<arch>/. The replay runs from the jar with
# no library property, no environment variable and no library path.
case "$(uname -s)" in Linux) P_OS=linux ;; Darwin) P_OS=macos ;; *) P_OS=windows ;; esac
case "$(uname -m)" in x86_64|amd64) P_ARCH=x86_64 ;; *) P_ARCH=aarch64 ;; esac
JARDIR="$OUT/jar"
mkdir -p "$JARDIR/native/$P_OS-$P_ARCH"
cp -R "$OUT/classes/." "$JARDIR/"
cp "$LIB" "$JARDIR/native/$P_OS-$P_ARCH/$(basename "$LIB")"
jar --create --file "$OUT/ricemath-spectral-core.jar" -C "$JARDIR" .
env -u RICEMATH_SPECTRAL_CORE_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  java --enable-native-access=ALL-UNNAMED -cp "$OUT/ricemath-spectral-core.jar:$OUT/test" com.ricemath.spectralcore.ReplayTest tests/fixtures/values.tsv
java --enable-native-access=ALL-UNNAMED -cp "$OUT/ricemath-spectral-core.jar:$OUT/test" com.ricemath.spectralcore.PlatformTest
python3 -I - <<'PY'
import re
import xml.etree.ElementTree as ET
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def text(tag):
    node = root.find("m:" + tag, ns)
    assert node is not None and node.text and node.text.strip(), "pom.xml lacks " + tag
    return node.text.strip()
for tag in ("groupId", "artifactId", "version", "name", "description", "url"):
    text(tag)
assert text("groupId") == "com.ricemath" and text("artifactId") == "ricemath-spectral-core"
for tag in ("licenses", "developers", "scm"):
    assert root.find("m:" + tag, ns) is not None, "pom.xml lacks " + tag
assert len(root.findall("m:licenses/m:license", ns)) == 2
assert root.find("m:dependencies", ns) is None, "pom.xml has a dependency"
cargo = re.search(r'^version = "([^"]+)"', open("Cargo.toml").read(), re.M).group(1)
assert text("version") == cargo, "pom version %s differs from Cargo.toml %s" % (text("version"), cargo)
print("pom.xml ok")
PY
