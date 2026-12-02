# Nested reassignment before a shared guard

This complexity challenge extends the reassigned-value guard by putting a
second adjustment inside the first branch. The original carry comparison
still selects which input reaches the merged return and optional effect.
[Primary fixture](../path-guard-reassigned-value/README.md)

The Smali isolates the full repository-generated `LBranchSweep;->test4104(II)I`
at `e0:l0:c0:m5` as `LPathGuardNestedReassignedValue;->evaluate(II)I` at
`e0:l0:c0:m0`. Resolving invoke identities confirmed that the header and
all 32 instructions across 64 code units match. The independent Java model
expresses the reachable paths.

After `mark(0)`, the carry becomes the incoming carry minus 3. A negative
carry enters `0x0e` from the branch at `0x0b`, calls `mark(1)`, and adds 3
to the input. The comparison at `0x17` selects `mark(2)` and subtracts the
adjusted input from the carry only if the adjusted input is at least 4.
The subsequent compare at `0x22` with 1 cannot select its target because it
reads the adjusted input on the same branch. Both reachable routes enter
`0x24` at `mark(3)`, then subtract the carry from 1 and call `mark(4)`.
The final compare at `0x34` skips `mark(5)` if the current input is greater
than -1. The return multiplies that input by 11 and adds the current carry.

All arithmetic uses signed 32-bit wrapping. The tests include an input
adjustment that crosses into the negative range and carry adjustments that
change the carry sign. Each invocation starts with an empty trace and a
supplied exception object. The model of native `mark(I)V` records the mark
before throwing that object if the selected number matches. A fault
selection of -1 disables faults.

| Input | Incoming carry | Fault at mark | Expected exit | Ordered marks |
| --- | --- | --- | --- | --- |
| -5 | 0 | -1 | -18 | 0, 1, 3, 4, 5 |
| -3 | 2 | -1 | 2 | 0, 1, 3, 4 |
| -4 | 0 | -1 | -7 | 0, 1, 3, 4, 5 |
| -5 | 3 | 1 | -54 | 0, 3, 4, 5 |
| 0 | 0 | 2 | 37 | 0, 1, 3, 4 |
| 1 | 0 | -1 | 52 | 0, 1, 2, 3, 4 |
| 1 | 0 | 2 | Supplied exception | 0, 1, 2 |
| -5 | 0 | 5 | Supplied exception | 0, 1, 3, 4, 5 |
| -3 | 2 | 5 | 2 | 0, 1, 3, 4 |
| 2147483647 | 0 | -1 | -2147483622 | 0, 1, 3, 4, 5 |
| 1 | -2147483648 | -1 | -2147483633 | 0, 3, 4 |
| 1 | -2147483645 | -1 | -2147483599 | 0, 1, 2, 3, 4 |
| -5 | 0 | 3 | Supplied exception | 0, 1, 3 |
| -5 | 0 | 4 | Supplied exception | 0, 1, 3, 4 |
| 1 | 0 | 0 | Supplied exception | 0 |

## Prepare and reproduce

Two assemblies using Smali 2.5.2, API 24 and OpenJDK 21.0.13 produced
identical DEX bytes. Set `SMALI_CLASSPATH` to the local assembler and its
dependencies. Set `DIANA_BASELINE` to the frozen `diana-reviewed` executable
from the path-select repair and `DIANA_CANDIDATE` to the integrated
`diana-all-comparisons` executable. Both builds used working trees based on
`1127a1ff`.
Their SHA-256 digests were
`8e174cda1923861c1a2ca86727e6ded2c571e4ebfe343d8056db55c8bc52a664` and
`2dd58189eecbc85baea194b45a083059a7aa02369e660ff0d3b915bcc294e61a`, respectively.

```sh
set -e
fixture=quality/fixtures/branches/path-guard-nested-reassigned-value
scratch=.cache/fixtures/path-guard-nested-reassigned-value
mkdir -p "$scratch"
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  -o "$scratch/classes.dex" "$fixture/PathGuardNestedReassignedValue.smali"
cp "$scratch/classes.dex" "$fixture/classes.dex"
java -cp "$SMALI_CLASSPATH" org.jf.baksmali.Main disassemble --api 24 --code-offsets \
  -o "$scratch/disassembled" "$fixture/classes.dex"
"$DIANA_BASELINE" get-method "$fixture/classes.dex" e0:l0:c0:m0
before_status=0
python3 quality/decbench run --binary "$DIANA_BASELINE" \
  --revision '1127a1ff+path-select-reviewed' \
  --suite dex-path-guard-nested-reassigned-value --output "$scratch/before.json" || before_status=$?
test "$before_status" -eq 1
python3 quality/decbench run --binary "$DIANA_CANDIDATE" \
  --revision '1127a1ff+all-replayed-comparisons' \
  --suite dex-path-guard-nested-reassigned-value --output "$scratch/after.json"
python3 quality/decbench compare --baseline "$scratch/before.json" \
  --candidate "$scratch/after.json" --gate --output "$scratch/compare.json"
```

The baseline compiled and failed eight of the fifteen behavior scenarios.
The integrated candidate passed all fifteen and the identity, publication, and
diagnostics checks on the same DEX. The earlier isolated `diana-two-capture`
build with SHA-256 `496238e83abc7ff6fcfabc2479b73d2ce025d8c6276b91f5ceefe3ab4c67e72d`
also passed all eighteen checks. An independent scratch control decoded
both original DEX code items in memory and executed the fifteen scenarios
with local `sub-int` and `rsub-int/lit8` handlers and the recording stub.
Both matched the expected return, ordered marks, and fault identity.
[Written review](review.md)
