"""CLI group graph checks. Also measure the deep-chain case without a test runner."""
import subprocess
import sys
import tempfile
from pathlib import Path
import time

with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / "groups.yaml"
    for count in [1, 2, 15, 16, 17, 200]:
        cycle = count < 3
        end = "C0" if cycle else "DIRECT"
        groups = [f"  - {{name: C{i}, type: select, proxies: [{f'C{i+1}' if i+1<count else end}]}}"
                  for i in range(count)]
        for strict in [False, True]:
            path.write_text(f"mixed-port: 0\nstrict-routing: {str(strict).lower()}\nproxy-groups:\n" +
                            "\n".join(groups) + "\nrules: ['MATCH,C0']")
            start = time.perf_counter()
            p = subprocess.run([sys.argv[1], "--check", path], capture_output=True, timeout=5)
            elapsed = time.perf_counter() - start
            assert bool(p.returncode) == (strict and count != 15), p.stderr
            if cycle:
                assert p.stderr.count(b"participates in a cycle") == 1, p.stderr
            elif count == 15:
                assert not p.stderr, p.stderr
            else:
                assert b"C0" in p.stderr and b"nesting exceeds 16" in p.stderr
            print(count, "strict", strict, "rc", p.returncode, f"{elapsed:.4f}s", p.stderr[:80])
