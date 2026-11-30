# cranelift-codegen, as Kova uses it

Cranelift 0.137.0 (Apache-2.0 WITH LLVM-exception, `LICENSE`), `tests/` and `benches/` removed.
One change, in `src/isa/x64/inst.isle` (search "Kova"): `is_nonzero` rules for `sadd_overflow` /
`ssub_overflow`, so a branch on the overflow flag is `add; jo` instead of `add; seto; test; jne`
(the unsigned add and the multiplications already had such rules). Wired by `[patch.crates-io]` in
Kova's `Cargo.toml`. Drop this copy if upstream gains the rule.
