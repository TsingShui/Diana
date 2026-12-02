# Effectful prefix before a decisive compound guard

This independently authored challenge adds a modeled call to the synthetic
`test102` control flow preserved by the [compound guard fixture](../compound-guard-fallback/).
The selected DEX method is `LEffectfulCompoundGuardFallback;->evaluate(II)I`
at `e0:l0:c0:m1`.

The original path resets the carry register to -3 before testing whether the
first input is at least 4. The high branch records mark 1 and subtracts the
carry from the first input. This challenge inserts `allow(I)Z` on the original
second argument at code unit `0x14`. Its true edge at `0x18` goes directly to
the mark 4 block at `0x33`. Its false edge reaches the original `carry != -1`
comparison at `0x1c`, which also enters that block. The alternative leading to
marks 2, 3, 5 and 6 remains in the prepared DEX. The actual carry prevents it
from executing under either helper result. Baksmali confirmed these code-unit
offsets and branch targets.

The Java source describes the reachable paths. The DEX declares native
`mark(I)V` and `allow(I)Z`. In the model, each helper records its argument
before optionally throwing the same supplied exception instance. An `allow`
call returns true for a positive argument and uses fault selector 10. Marks
use their own argument as the selector. A selector of -1 disables faults.
Each modeled invocation starts with an empty recording and uses signed
32-bit arithmetic.

| First input | Second input | Fault selector | Expected exit | Ordered events |
| ---: | ---: | ---: | --- | --- |
| 4 | 1 | -1 | -110 | 0, 1, allow(1), 4, 8, 9 |
| 4 | 0 | -1 | -110 | 0, 1, allow(0), 4, 8, 9 |
| 5 | -3 | -1 | -121 | 0, 1, allow(-3), 4, 8, 9 |
| 3 | 1 | 10 | 24 | 0, 7 |
| 1 | -5 | 10 | 2 | 0, 7, 9 |
| 4 | 1 | 10 | Supplied exception | 0, 1, allow(1) |
| 4 | 0 | 4 | Supplied exception | 0, 1, allow(0), 4 |
| 4 | 1 | 1 | Supplied exception | 0, 1 |
| 4 | 1 | 9 | Supplied exception | 0, 1, allow(1), 4, 8, 9 |
| 2147483647 | 0 | -1 | 2147483593 | 0, 1, allow(0), 4, 8, 9 |
| -2147483648 | 7 | -1 | 2147483639 | 0, 7 |

## Prepare and reproduce

Prepared twice with identical DEX bytes using Smali 2.5.2, API 24 and
OpenJDK 21. Set `SMALI_CLASSPATH` to the local assembler and its dependencies.
Set `DIANA_BASELINE` to the frozen branch-join build from the working tree
based on `1127a1ff`, recorded as `1127a1ff+branch-join-final`.

```sh
set -e
fixture=quality/fixtures/branches/effectful-compound-guard-fallback
scratch=.cache/fixtures/effectful-compound-guard-fallback
mkdir -p "$scratch"
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  -o "$scratch/classes.dex" "$fixture/EffectfulCompoundGuardFallback.smali"
cp "$scratch/classes.dex" "$fixture/classes.dex"
java -cp "$SMALI_CLASSPATH" org.jf.baksmali.Main disassemble --api 24 --code-offsets \
  -o "$scratch/disassembled" "$fixture/classes.dex"
"$DIANA_BASELINE" get-method "$fixture/classes.dex" e0:l0:c0:m1
python3 quality/decbench run --binary "$DIANA_BASELINE" \
  --revision '1127a1ff+branch-join-final' \
  --suite dex-effectful-compound-guard-fallback --output "$scratch/before.json"
```

The frozen baseline builds both compound guards with an undeclared `value`.
Javac reports it twice, the compilability check fails, and all eleven
recovered-Java scenarios are unchecked. The authored Java control and a
separate scratch raw DEX execution agreed on all eleven expectations. The
raw control used local handlers for `sub-int` and `rsub-int/lit8`, with
recording stubs for the two native helpers.

The candidate `diana-candidate`, built from the working tree based on
`1127a1ff`, passed the Java compilability check, all eleven modeled scenarios,
and the three identity, publication, and diagnostics checks on the same DEX.
Its executable SHA-256 was
`274f89b33e95b711f9cfd3f45262e4b65c468d0a0021117fe6cd58ba30d43e01`.
Set `DIANA_CANDIDATE` to the candidate executable to repeat the check.

```sh
python3 quality/decbench run --binary "$DIANA_CANDIDATE" \
  --revision '1127a1ff+compound-guard-fallback' \
  --suite dex-effectful-compound-guard-fallback --output "$scratch/after.json"
```

[Written review](review.md)
