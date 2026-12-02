# Compound guard with an unreachable fallback

This repository-authored fixture isolates the full synthetic generated method
`LBranchSweep;->test102(II)I` from the branch sweep. The selected fixture
method is `LCompoundGuardFallback;->evaluate(II)I` at `e0:l0:c0:m0`.
The class, method, and helper owner names were updated for the fixture.
The two assembled methods have identical register counts and all 51
instructions at the same 104 code units after resolving invoke identities.
The Smali retains the unreachable branches and their arithmetic. The Java
reference expresses the reachable paths and provides the recording helper.

After event 0, the DEX overwrites the incoming carry with -3. The branch
at code unit `0x0b` separates keys below 4. Those keys record event 7 and set
the carry to -9. Key 1 reaches event 9, and the other low keys return directly.
On the upper path, event 1 precedes adding 3 to the key. The comparison
`-3 != -1` at `0x16` selects the block at `0x2d`. It records event 4 and
subtracts the adjusted key from -3. The comparison at `0x36` then enters
event 8 and resets the carry to zero before event 9. Events 2, 3, 5, and 6
belong to the unreachable fallback. The return uses signed 32-bit arithmetic.

Each scenario starts with an empty trace and a supplied exception object.
The Java model of native `mark(I)V` appends the argument before throwing that
object if the mark matches the selected fault. A value of -1 disables faults.

| Key | Incoming carry | Fault at mark | Expected exit | Ordered marks |
| --- | --- | --- | --- | --- |
| 3 | 99 | -1 | 24 | 0, 7 |
| 1 | -99 | -1 | 2 | 0, 7, 9 |
| 4 | -1 | -1 | -110 | 0, 1, 4, 8, 9 |
| 4 | 99 | -1 | -110 | 0, 1, 4, 8, 9 |
| 2147483647 | 1 | -1 | 2147483593 | 0, 1, 4, 8, 9 |
| -2147483648 | 1 | -1 | 2147483639 | 0, 7 |
| 4 | 0 | 2 | -110 | 0, 1, 4, 8, 9 |
| 4 | 0 | 0 | Supplied exception | 0 |
| 4 | 0 | 1 | Supplied exception | 0, 1 |
| 4 | 0 | 4 | Supplied exception | 0, 1, 4 |
| 4 | 0 | 8 | Supplied exception | 0, 1, 4, 8 |
| 1 | 0 | 9 | Supplied exception | 0, 7, 9 |
| 3 | 0 | 9 | 24 | 0, 7 |

## Prepare and reproduce

Two assemblies with Smali 2.5.2, API 24 and OpenJDK 21.0.13 produced identical
DEX bytes. Set `SMALI_CLASSPATH` to the local assembler and its dependencies.
Set `DIANA_BASELINE` to the frozen `diana-final` build from the preceding
branch-join repair, based on `1127a1ff` with SHA-256
`146fe3a995baa198f9fca2d1b78154899d53b606df8c457b848cc3568251e07a`.

```sh
set -e
fixture=quality/fixtures/branches/compound-guard-fallback
scratch=.cache/fixtures/compound-guard-fallback
mkdir -p "$scratch"
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  -o "$scratch/classes.dex" "$fixture/CompoundGuardFallback.smali"
cp "$scratch/classes.dex" "$fixture/classes.dex"
java -cp "$SMALI_CLASSPATH" org.jf.baksmali.Main disassemble --code-offsets \
  -o "$scratch/disassembled" "$scratch/classes.dex"
"$DIANA_BASELINE" get-method "$fixture/classes.dex" e0:l0:c0:m0
python3 quality/decbench run --binary "$DIANA_BASELINE" \
  --revision '1127a1ff+branch-join-final' \
  --suite dex-compound-guard-fallback --output "$scratch/before.json"
```

The baseline published the selected method with empty Diana diagnostics. The
fixture compilation check failed because javac found two uses of undeclared
`value` in compound conditions after `-3 != -1`. The authored Java matched
all thirteen scenarios. A separate scratch raw DEX control ran both the
generated and isolated methods with test-local integer subtraction and
reverse-subtract handlers. Both matched all thirteen expected outcomes.
The baseline recovered behavior scenarios are unchecked because compilation
failed.

The candidate `diana-candidate`, built from the working tree based on
`1127a1ff`, passed the Java compilability check, all thirteen modeled scenarios,
and the three identity, publication, and diagnostics checks on the same DEX.
Its executable SHA-256 was
`274f89b33e95b711f9cfd3f45262e4b65c468d0a0021117fe6cd58ba30d43e01`.
Set `DIANA_CANDIDATE` to the candidate executable to repeat the check.

```sh
python3 quality/decbench run --binary "$DIANA_CANDIDATE" \
  --revision '1127a1ff+compound-guard-fallback' \
  --suite dex-compound-guard-fallback --output "$scratch/after.json"
```

[Written review](review.md)
