from pathlib import Path

LIMIT = 98
p = Path("matlab/tests/test_shapes.m")
out = []
for line in p.read_text().rstrip("\n").split("\n"):
    if len(line) <= 100:
        out.append(line)
        continue
    prefix = "%!   " if line.startswith("%!") else "    "
    cur = line
    while len(cur) > 100:
        cut = cur.rfind(", ", 0, LIMIT - 4)
        if cut < 0:
            cut = cur.rfind(" ", 0, LIMIT - 4)
        out.append(cur[: cut + 1] + " ...")
        cur = prefix + cur[cut + 2 :]
    out.append(cur)
p.write_text("\n".join(out) + "\n")
