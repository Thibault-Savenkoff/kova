#!/bin/sh
# Speed of Kova against Rust (`-O`, and `-O` with overflow checks, which Kova always does).
# Usage: sh bench/run.sh [kova]   (default: the kova on PATH). Needs rustc.
export LC_ALL=C
K=${1:-kova}
D=$(mktemp -d)
for b in fib sieve collatz; do
    $K build bench/$b.kova -o $D/k_$b >/dev/null 2>&1
    rustc -O bench/$b.rs -o $D/r_$b 2>/dev/null
    rustc -O -C overflow-checks=on bench/$b.rs -o $D/c_$b 2>/dev/null
    for x in k r c; do
        s=$(date +%s.%N)
        $D/${x}_$b >/dev/null
        e=$(date +%s.%N)
        printf "%-8s %s %.2fs\n" $b $x "$(echo "$e - $s" | bc)"
    done
done
command rm -r $D
