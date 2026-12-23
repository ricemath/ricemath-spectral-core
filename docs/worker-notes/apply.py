from pathlib import Path

p = Path("tools/matlab/gen_mex.py")
s = p.read_text()
a = s.index("def buffer_adapter(")
b = s.index("def make_buffer_table(")
new = Path("docs/worker-notes/patch_adapter.txt").read_text()
p.write_text(s[:a] + new + s[b:])
