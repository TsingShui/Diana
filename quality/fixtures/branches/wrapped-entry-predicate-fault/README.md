# A fault after a decrement selected by a wrapped comparison

This complexity challenge extends the [wrapped entry predicate fixture](../wrapped-entry-predicate/README.md). It inserts mark 12 immediately after the branch-specific decrement, before the shared continuation. The new native call observes only the predecessor that decrements the carry. A fault at mark 12 stops the method before the shared mark 10 and any final assignment.

`LWrappedEntryPredicateFault;->evaluate(II)I` is selected at
`e0:l0:c0:m0`. The entry XOR at code offset `0x07` supplies the branch at
`0x0b`. The nonnegative path calls mark 1 and multiplies the same XOR by
three at `0x12`. Its signed result is compared with -1 at `0x16`. On
success the branch calls mark 8, puts the incoming carry into the result
register, calls mark 9 and decrements the carry. The shared tail calls
mark 10 and subtracts the current carry from -3. A nonnegative new carry
reaches mark 11 and becomes the return's multiplicand. The return always
combines that multiplicand and current carry as specified by the DEX.

The challenge calls mark 12 at code offset `0x66` and moves the shared mark 10 to offset `0x6b`. The valid paths through the unchanged comparisons keep their original branch order. Every scenario was checked against the 61 instructions and 126 code units of this challenge.

The recovered Java reuses the original multiplication test while selecting
which carry reaches the common tail. It needs the XOR still held at the
original comparison. The later assignment of the incoming carry to the
same source local changes which branch the replay chooses if it uses that
overwritten value.

All arithmetic uses signed 32-bit wrapping. The original native
`mark(I)V` is modeled as recording the mark before optionally throwing a
supplied exception object. Each invocation starts with an empty trace. A
fault selection of -1 disables faults. The reference Java and independent
DEX instruction replay agreed on all these cases.

| First | Second | Fault at mark | Expected exit | Ordered marks |
| --- | --- | --- | --- | --- |
| -8 | -8 | -1 | 72 | 0, 1, 8, 9, 12, 10, 11 |
| -2147483648 | -2147483648 | -1 | -24 | 0, 1, 8, 9, 12, 10, 11 |
| -8 | -8 | 12 | Supplied exception | 0, 1, 8, 9, 12 |
| -2147483648 | -2147483648 | 12 | Supplied exception | 0, 1, 8, 9, 12 |
| 1431655765 | 0 | 12 | -33 | 0, 1, 2, 3, 4 |
| -2147483648 | 0 | 12 | -2147483648 | 0, 4 |
| -1431655762 | -8 | 12 | Supplied exception | 0, 1, 8, 9, 12 |
| -1000000008 | -8 | 12 | 60 | 0, 1, 2, 3, 10, 11 |
| -8 | -8 | 9 | Supplied exception | 0, 1, 8, 9 |
| -8 | -8 | 10 | Supplied exception | 0, 1, 8, 9, 12, 10 |
| -8 | -8 | 11 | Supplied exception | 0, 1, 8, 9, 12, 10, 11 |
| 1 | 3 | 11 | 28 | 0, 1, 8, 9, 12, 10 |
| -1 | -1 | -1 | -12 | 0, 1, 8, 9, 12, 10 |
| 2147483647 | -2147483648 | 0 | Supplied exception | 0 |

## Prepare and reproduce

Smali 2.5.2, API 24 and OpenJDK 21.0.13 produced identical bytes on two
assemblies. Set `SMALI_CLASSPATH` to the assembler and dependencies. Set
`DIANA_BASELINE` and `DIANA_CANDIDATE` to the exact before and after
executables. Both were built from working trees based on `1127a1ff`.
Baseline SHA-256 was
`2dd58189eecbc85baea194b45a083059a7aa02369e660ff0d3b915bcc294e61a`.
Candidate SHA-256 was
`d78ef9abc7088cf14a76f398dcec448e0941ad182af698c85e40577377cf8feb`.

```sh
set -e
fixture=quality/fixtures/branches/wrapped-entry-predicate-fault
scratch=.cache/fixtures/wrapped-entry-predicate-fault
mkdir -p "$scratch"
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  -o "$scratch/classes.dex" "$fixture/WrappedEntryPredicateFault.smali"
cp "$scratch/classes.dex" "$fixture/classes.dex"
java -cp "$SMALI_CLASSPATH" org.jf.baksmali.Main disassemble --api 24 \
  --code-offsets -o "$scratch/disassembled" "$fixture/classes.dex"
"$DIANA_BASELINE" get-method "$fixture/classes.dex" e0:l0:c0:m0
before_status=0
python3 quality/decbench run --binary "$DIANA_BASELINE" \
  --suite dex-wrapped-entry-predicate-fault --output "$scratch/before.json" || before_status=$?
test "$before_status" -eq 1
python3 quality/decbench run --binary "$DIANA_CANDIDATE" \
  --suite dex-wrapped-entry-predicate-fault --output "$scratch/after.json"
python3 quality/decbench compare --baseline "$scratch/before.json" \
  --candidate "$scratch/after.json" --gate --output "$scratch/compare.json"
```

The baseline compiled and failed 3 of the 14 behavior checks. The
candidate passed all 14 on the same DEX. [Written review](review.md)
