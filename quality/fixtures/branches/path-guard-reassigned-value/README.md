# Path guard after reassignment

This repository-authored fixture isolates the exact generated
`LBranchSweep;->test1072(II)I` at `e0:l0:c0:m73`. The selected fixture member
is `LPathGuardReassignedValue;->evaluate(II)I` at `e0:l0:c0:m0`. Independent
decoding matched the normalized register header, 69 instructions, and 139 code
units after resolving the recording helper in the generated and isolated DEX.
The Smali retains the original control and register updates. The Java
reference expresses the reachable paths and supplies the recording helper.

After mark 0, the subtraction of the first input from the second selects the
region at `0x0b`. A difference below -1 records marks 1 and 5, reaches mark 13,
and returns the difference plus one. The other region records mark 4, XORs
the difference with the first input at `0x34`, and records mark 9. The first
input then selects a path at `0x65`. Negative input reaches mark 11, assigns
-3 to the carry, then falls into marks 12 and 13. Input 4 reaches marks 12
and 13 after mark 10. Other nonnegative inputs return directly after mark 10.

The supplied exception escapes when its selected mark is reached, after the
mark is recorded. Every invocation starts with an empty trace. A fault
selector of -1 disables faults. All arithmetic uses signed 32-bit values.

| Input | Incoming carry | Fault at mark | Expected exit | Ordered marks |
| --- | --- | --- | --- | --- |
| -5 | 0 | -1 | 53 | 0, 4, 9, 11, 12, 13 |
| -5 | -6 | -1 | 53 | 0, 4, 9, 11, 12, 13 |
| -5 | 0 | 11 | Supplied exception | 0, 4, 9, 11 |
| -5 | 0 | 12 | Supplied exception | 0, 4, 9, 11, 12 |
| -5 | 0 | 13 | Supplied exception | 0, 4, 9, 11, 12, 13 |
| 4 | 3 | -1 | -48 | 0, 4, 9, 10, 12, 13 |
| 4 | 4 | -1 | -39 | 0, 4, 9, 10, 12, 13 |
| 4 | 3 | 12 | Supplied exception | 0, 4, 9, 10, 12 |
| 2 | 2 | -1 | 24 | 0, 4, 9, 10 |
| 2 | 2 | 13 | 24 | 0, 4, 9, 10 |
| 2 | 2 | 10 | Supplied exception | 0, 4, 9, 10 |
| -5 | -7 | 11 | -1 | 0, 1, 5, 13 |
| -5 | -7 | 13 | Supplied exception | 0, 1, 5, 13 |
| -2147483648 | -2147483648 | -1 | 2147483646 | 0, 4, 9, 11, 12, 13 |
| 2147483647 | -2147483648 | -1 | -13 | 0, 4, 9, 10 |

## Prepare and replay

Two Smali 2.5.2 API 24 assemblies using OpenJDK 21.0.13 produced identical
DEX bytes. Set `SMALI_CLASSPATH` to the local assembler and its dependencies.
Set `DIANA_BASELINE` to `diana-reviewed`, SHA-256
`8e174cda1923861c1a2ca86727e6ded2c571e4ebfe343d8056db55c8bc52a664`, and
`DIANA_CANDIDATE` to the integrated `diana-all-comparisons` build, SHA-256
`2dd58189eecbc85baea194b45a083059a7aa02369e660ff0d3b915bcc294e61a`.
Both working trees are based on `1127a1ff`.

```sh
set -e
fixture=quality/fixtures/branches/path-guard-reassigned-value
scratch=.cache/fixtures/path-guard-reassigned-value
mkdir -p "$scratch"
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  -o "$scratch/classes.dex" "$fixture/PathGuardReassignedValue.smali"
cp "$scratch/classes.dex" "$fixture/classes.dex"
java -cp "$SMALI_CLASSPATH" org.jf.baksmali.Main disassemble --api 24 --code-offsets \
  -o "$scratch/disassembled" "$scratch/classes.dex"
"$DIANA_BASELINE" get-method "$fixture/classes.dex" e0:l0:c0:m0
before_status=0
python3 quality/decbench run --binary "$DIANA_BASELINE" \
  --revision '1127a1ff+path-select-reviewed' \
  --suite dex-path-guard-reassigned-value --output "$scratch/official-before.json" || before_status=$?
test "$before_status" -eq 1
python3 quality/decbench run --binary "$DIANA_CANDIDATE" \
  --revision '1127a1ff+all-replayed-comparisons' \
  --suite dex-path-guard-reassigned-value --output "$scratch/official-after.json"
python3 quality/decbench compare --baseline "$scratch/official-before.json" \
  --candidate "$scratch/official-after.json" --gate --output "$scratch/official-compare.json"
```

The reviewed baseline compiles and fails eight of fifteen runtime scenarios.
For `(-5, 0)` it returns -56 after `0/4/9/13`. The candidate restores both
marks and returns 53. All fifteen candidate scenarios and four publication,
identity, diagnostics, and Java compilability checks pass. The isolated
`diana-two-capture` build with SHA-256
`496238e83abc7ff6fcfabc2479b73d2ce025d8c6276b91f5ceefe3ab4c67e72d`
also passed all nineteen checks. Earlier scratch raw checks of the generated
and isolated DEX agreed with all fifteen
expected outcomes using a local `sub-int` handler. [Written review](review.md)
