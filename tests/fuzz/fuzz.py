#!/usr/bin/env python3
"""Mutation fuzzer: `kova run` (interpreter) and `kova build` (native) must agree.

Usage: python3 tests/fuzz/fuzz.py [--kova PATH] [--count N] [--seed S] [--jobs J]

Takes the programs of tests/ok that touch no files, network, clock or windows, changes a few
numbers, operators or lines, and compares stdout, stderr and the exit code of both ways of running.
A program that does not compile is skipped. Differences are kept in tests/fuzz/found/.
"""
import argparse, os, random, re, subprocess, sys, tempfile
from multiprocessing import Pool

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SKIP = re.compile(r"import |files\.|system\.|web\.|threads|sleep|random|\.now|today|read_line|ui\.|serve|extern|sqlite|secure|// (args|stdin):|header|mode (build|run)")
OPS = [("+", "-"), ("-", "+"), ("*", "+"), ("<", "<="), ("<=", "<"), (">", ">="), (">=", ">"), ("=", "!="), ("/", "%"), ("%", "/")]

def sources():
    out = []
    ok = os.path.join(ROOT, "tests", "ok")
    for name in sorted(os.listdir(ok)):
        if name.endswith(".kova"):
            text = open(os.path.join(ok, name)).read()
            if not SKIP.search(text):
                out.append(text)
    return out

def mutate(text, rng):
    lines = text.split("\n")
    for _ in range(rng.randint(1, 3)):
        kind = rng.randrange(4)
        k = rng.randrange(len(lines))
        if lines[k].lstrip().startswith("//"):
            continue
        if kind == 0:
            nums = list(re.finditer(r"\b\d+\b", lines[k]))
            if nums:
                m = rng.choice(nums)
                new = rng.choice(["0", "1", "2", "-1", "255", "256", "9223372036854775807", str(int(m.group()) + rng.randint(-3, 3))])
                lines[k] = lines[k][:m.start()] + new + lines[k][m.end():]
        elif kind == 1:
            a, b = rng.choice(OPS)
            i = lines[k].find(" " + a + " ")
            if i >= 0:
                lines[k] = lines[k][:i] + " " + b + " " + lines[k][i + len(a) + 2:]
        elif kind == 2 and len(lines) > 3:
            del lines[k]
        else:
            j = rng.randrange(len(lines))
            lines[k], lines[j] = lines[j], lines[k]
    return "\n".join(lines)

def run(cmd, tmp):
    try:
        p = subprocess.run(cmd, capture_output=True, timeout=4, cwd=tmp, env={**os.environ, "KOVA_LANG": "en"})
        return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired:
        return "timeout", b"", b""

def one(args):
    kova, text, n = args
    with tempfile.TemporaryDirectory() as tmp:
        path = os.path.join(tmp, "p.kova")
        open(path, "w").write(text)
        b = run([kova, "build", path, "-o", os.path.join(tmp, "p")], tmp)
        if b[0] != 0:
            return None
        a = run([kova, "run", path], tmp)
        b = run([os.path.join(tmp, "p")], tmp)
        if "timeout" in (a[0], b[0]):
            return None
        # A run's "called from" lines and paths differ by file name only.
        norm = lambda e: e.replace(path.encode(), b"p.kova").replace(os.path.join(tmp, "p").encode(), b"p.kova")
        if a[0] != b[0] or a[1] != b[1] or norm(a[2]) != norm(b[2]):
            return (text, a, b)
    return "same"

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--kova", default="kova")
    ap.add_argument("--count", type=int, default=2000)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    o = ap.parse_args()
    if os.sep in o.kova:
        o.kova = os.path.abspath(o.kova)
    rng = random.Random(o.seed)
    base = sources()
    work = [(o.kova, mutate(rng.choice(base), rng), n) for n in range(o.count)]
    found = compared = 0
    out = os.path.join(ROOT, "tests", "fuzz", "found")
    with Pool(o.jobs) as pool:
        for r in pool.imap_unordered(one, work, chunksize=4):
            compared += r is not None
            if r and r != "same":
                found += 1
                os.makedirs(out, exist_ok=True)
                open(os.path.join(out, f"{o.seed}-{found}.kova"), "w").write(r[0])
                print(f"DIFFERENT #{found}: run={r[1][0]} build={r[2][0]}\n  run  stdout={r[1][1][:200]!r} stderr={r[1][2][:200]!r}\n  build stdout={r[2][1][:200]!r} stderr={r[2][2][:200]!r}")
    print(f"{o.count} programs, {compared} compared, {found} differences")
    sys.exit(1 if found else 0)

if __name__ == "__main__":
    main()
