# Path guard with an unreachable value fallback

This repository-authored fixture isolates the full synthetic branch-sweep
method `LBranchSweep;->test229(II)I`. The selected fixture method is
`LPathGuardFallback;->evaluate(II)I` at `e0:l0:c0:m0`. Independent decoding
matched the register header and all 31 instructions over 63 code units after
resolving the renamed recording helper. The Smali preserves the guarded
assignments. The Java reference expresses the reachable paths.

The entry records mark 0 and computes the XOR of the two inputs. The branch
at `0x0b` goes to mark 5 if the second input differs from 4. Mark 5 then
precedes multiplying that input by -2. The other path records mark 1 and
tests the same second input again at `0x16`. It still equals 4, so marks 2
and 3 run and set the XOR accumulator to 2. The comparison at `0x28` then
jumps to the return with second input 4. The block at `0x2a` that records mark
4 and changes the second input is unreachable through either incoming edge.

The Java recording model starts with an empty trace and a supplied exception
object. Native `mark(I)V` appends its input and throws that object if the mark
matches the configured fault. A value of -1 disables faults. Arithmetic wraps
as signed 32-bit integers.

| Input | Selector | Fault at mark | Expected exit | Ordered marks |
| --- | --- | --- | --- | --- |
| 9 | 4 | -1 | 26 | 0, 1, 2, 3 |
| 2147483647 | 4 | -1 | 26 | 0, 1, 2, 3 |
| 9 | 3 | -1 | 104 | 0, 5 |
| -5 | 5 | -1 | -32 | 0, 5 |
| -2147483648 | 2147483647 | -1 | -9 | 0, 5 |
| 2147483647 | -2147483648 | -1 | -11 | 0, 5 |
| 9 | 4 | 4 | 26 | 0, 1, 2, 3 |
| 9 | 4 | 5 | 26 | 0, 1, 2, 3 |
| 9 | 3 | 2 | 104 | 0, 5 |
| 9 | 4 | 1 | Supplied exception | 0, 1 |
| 9 | 4 | 2 | Supplied exception | 0, 1, 2 |
| 9 | 4 | 3 | Supplied exception | 0, 1, 2, 3 |
| -5 | 5 | 5 | Supplied exception | 0, 5 |

## Prepare and reproduce

Two assemblies with Smali 2.5.2, API 24 and OpenJDK 21.0.13 produced identical
DEX bytes. Set `SMALI_CLASSPATH` to the local assembler and its dependencies.
Set `DIANA_BASELINE` to the frozen `diana-candidate` build from the preceding
compound-guard repair, based on `1127a1ff` with SHA-256
`274f89b33e95b711f9cfd3f45262e4b65c468d0a0021117fe6cd58ba30d43e01`.

```sh
set -e
fixture=quality/fixtures/branches/path-guard-fallback
scratch=.cache/fixtures/path-guard-fallback
mkdir -p "$scratch"
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  -o "$scratch/classes.dex" "$fixture/PathGuardFallback.smali"
cp "$scratch/classes.dex" "$fixture/classes.dex"
java -cp "$SMALI_CLASSPATH" org.jf.baksmali.Main disassemble --code-offsets \
  -o "$scratch/disassembled" "$scratch/classes.dex"
"$DIANA_BASELINE" get-method "$fixture/classes.dex" e0:l0:c0:m0
before_status=0
python3 quality/decbench run --binary "$DIANA_BASELINE" \
  --revision '1127a1ff+compound-guard-fallback' \
  --suite dex-path-guard-fallback --output "$scratch/before.json" || before_status=$?
test "$before_status" -eq 2
```

The frozen build publishes the selected method with empty Diana diagnostics.
The return following mark 5 includes `(i2 != 4 ? i2 : value) * -2`. Javac
reports that `value` is undeclared. The fixture records a compilability failure
and leaves thirteen recovered executions unchecked. The authored Java and raw
DEX controls agree with all thirteen outcomes on the generated and isolated
methods.

The candidate built from the working tree based on `1127a1ff` passed all
seventeen checks, including Java compilability and the thirteen modeled
scenarios with matching raw controls. The tested `diana-reviewed` executable had
SHA-256 `8e174cda1923861c1a2ca86727e6ded2c571e4ebfe343d8056db55c8bc52a664`.
Set `DIANA_CANDIDATE` to that executable to repeat the check.

```sh
python3 quality/decbench run --binary "$DIANA_CANDIDATE" \
  --revision '1127a1ff+path-select-reviewed' \
  --suite dex-path-guard-fallback --output "$scratch/after.json"
```

[Written review](review.md)
