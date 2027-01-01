# Each language gate must name its required compiler or runtime when it is missing.
echo "== Language gates: missing tools stop each script"
mkdir -p target/language-gate-tools/bin
for tool in bash dirname readlink; do
  ln -sf "$(command -v "$tool")" "target/language-gate-tools/bin/$tool"
done
limited_path="$PWD/target/language-gate-tools/bin"
for entry in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  set -- $entry
  script="$1/gate.sh"
  tool="$2"
  output="target/language-gate-tools/$1.out"
  status=0
  PATH="$limited_path" bash "$script" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    echo "Language gate check failed: $script (status $status, expected MISSING TOOL: $tool)" >&2
    exit 1
  fi
  if grep -Eq 'S[K]IPPED' "$script"; then
    echo "Language gate check failed: $script contains a skipped check" >&2
    exit 1
  fi
done
echo "Language gates: all missing tools stop with a named error"
