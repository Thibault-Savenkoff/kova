#!/bin/sh
# Speed of Kova against Rust: `-O`, and `-O` with overflow checks (which Kova always does).
# Usage: sh bench/run.sh [kova [program...]]   (default: the kova on PATH, every program). Needs rustc.
# Prints seconds for Kova, Rust and Rust+checks, then Kova / Rust.
export LC_ALL=C
K=${1:-kova}
[ $# -gt 0 ] && shift
PROGRAMS=${*:-"fib sieve collatz floats listsum structs maps"}
D=$(mktemp -d)
now() { date +%s.%N; }
printf "%-9s %7s %7s %7s %6s\n" program kova rust rust+chk ratio
for b in $PROGRAMS; do
    $K build bench/$b.kova -o $D/k_$b >/dev/null 2>&1
    rustc -O bench/$b.rs -o $D/r_$b 2>/dev/null
    rustc -O -C overflow-checks=on bench/$b.rs -o $D/c_$b 2>/dev/null
    t=""
    for x in k r c; do
        s=$(now)
        $D/${x}_$b >/dev/null
        e=$(now)
        t="$t $(echo "$e - $s" | bc)"
    done
    set -- $t
    printf "%-9s %7.2f %7.2f %7.2f %6.2f\n" $b $1 $2 $3 "$(echo "$1 / $2" | bc -l)"
done
command rm -r $D
