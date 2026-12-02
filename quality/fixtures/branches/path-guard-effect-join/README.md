# Repeated path guards before a shared effect sequence

This complexity challenge extends the path-dependent fallback in
`path-guard-fallback`. The independent synthetic method adds complementary
guards that repeat across nested conditions, different values for a live
carry, and a shared sequence of three calls. [Primary fixture](../path-guard-fallback/README.md)

The assembly isolates the generated `LBranchSweep;->test1040(II)I` at
`e0:l0:c0:m41` as `LPathGuardEffectJoin;->evaluate(II)I` at `e0:l0:c0:m0`.
An instruction comparison after resolving invoke identities confirmed the
same code item header and all 70 instructions across 144 code units. The
Smali keeps the alternate blocks. The independent Java reference explains
the reachable effects and return.

The method calls `mark(0)`, resets the carry to -1, and branches at `0x0b`.
Inputs at most 4 call `mark(1)` and double the carry. Their carry is -2, so
the comparison against 1 at `0x16` falls through to a jump to `0x77`.
Inputs above 4 enter `0x5a`, call `mark(8)`, and subtract the carry from the
input. Their carry remains -1, so the comparison at `0x63` selects `0x71`
for `mark(10)`. Both paths call marks 11, 12, and 13 in that order. The last
block sets the return operand to -1 and returns -11 plus the carry.

The incoming carry is overwritten. Arithmetic uses signed 32-bit wrapping,
including the upper path subtraction when the input is the maximum integer.
Each scenario starts with an empty trace and one supplied exception object.
The model of native `mark(I)V` appends its argument before throwing that
object on a matching fault selection. A selection of -1 disables faults.

| Input | Incoming carry | Fault at mark | Expected exit | Ordered marks |
| --- | --- | --- | --- | --- |
| 4 | 99 | -1 | -13 | 0, 1, 11, 12, 13 |
| 5 | -99 | -1 | -12 | 0, 8, 10, 11, 12, 13 |
| -2147483648 | 4 | -1 | -13 | 0, 1, 11, 12, 13 |
| 2147483647 | 1 | -1 | -12 | 0, 8, 10, 11, 12, 13 |
| 4 | 0 | 7 | -13 | 0, 1, 11, 12, 13 |
| 5 | 0 | 9 | -12 | 0, 8, 10, 11, 12, 13 |
| 5 | 0 | 0 | Supplied exception | 0 |
| 4 | 0 | 1 | Supplied exception | 0, 1 |
| 5 | 0 | 8 | Supplied exception | 0, 8 |
| 5 | 0 | 10 | Supplied exception | 0, 8, 10 |
| 4 | 0 | 10 | -13 | 0, 1, 11, 12, 13 |
| 4 | 0 | 11 | Supplied exception | 0, 1, 11 |
| 5 | 0 | 12 | Supplied exception | 0, 8, 10, 11, 12 |
| 5 | 0 | 13 | Supplied exception | 0, 8, 10, 11, 12, 13 |

## Prepare and reproduce

Two assemblies using Smali 2.5.2, API 24 and OpenJDK 21.0.13 produced
identical DEX bytes. Set `SMALI_CLASSPATH` to the local assembler and its
dependencies and `DIANA_BASELINE` to the frozen `diana-candidate` executable
from the compound-guard repair, based on `1127a1ff`. Its SHA-256 was
`274f89b33e95b711f9cfd3f45262e4b65c468d0a0021117fe6cd58ba30d43e01`.

```sh
set -e
fixture=quality/fixtures/branches/path-guard-effect-join
scratch=.cache/fixtures/path-guard-effect-join
mkdir -p "$scratch"
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  -o "$scratch/classes.dex" "$fixture/PathGuardEffectJoin.smali"
cp "$scratch/classes.dex" "$fixture/classes.dex"
java -cp "$SMALI_CLASSPATH" org.jf.baksmali.Main disassemble --api 24 --code-offsets \
  -o "$scratch/disassembled" "$fixture/classes.dex"
"$DIANA_BASELINE" get-method "$fixture/classes.dex" e0:l0:c0:m0
before_status=0
python3 quality/decbench run --binary "$DIANA_BASELINE" \
  --revision '1127a1ff+compound-guard-fallback' \
  --suite dex-path-guard-effect-join --output "$scratch/before.json" || before_status=$?
test "$before_status" -eq 2
```

The baseline published the selected method with empty Diana diagnostics.
The Java compilation check failed on two reads of undeclared `value`.
The recovered behavior scenarios were unchecked because compilation failed.
The authored Java matched all fourteen scenarios. A separate scratch raw DEX
control used a local `sub-int` handler and a recording stub, and matched
all fourteen outcomes on both the generated method and the isolated DEX.

The candidate built from the working tree based on `1127a1ff` passed all
eighteen checks, including Java compilability and the fourteen modeled
scenarios. The tested `diana-reviewed` executable had SHA-256
`8e174cda1923861c1a2ca86727e6ded2c571e4ebfe343d8056db55c8bc52a664`.
Set `DIANA_CANDIDATE` to that executable to repeat the check.

```sh
python3 quality/decbench run --binary "$DIANA_CANDIDATE" \
  --revision '1127a1ff+path-select-reviewed' \
  --suite dex-path-guard-effect-join --output "$scratch/after.json"
```

[Written review](review.md)
