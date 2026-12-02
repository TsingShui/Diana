# Wrapped entry predicate after reassignment review

The source projection preserves the first direct test of the original XOR.
The replayed multiplication test also must read that XOR. The decompiled
local holding the XOR is overwritten by the incoming carry on the mark 8
path. Replaying the multiply against that carry loses the mark 9 update
when selecting the value for mark 10. At inputs `(-8,-8)`, the exact XOR
is zero and zero times three is greater than -1. Mark 9 decrements the
carry from -8 to -9. The shared subtraction produces 6 and the return
is 72. The baseline replay multiplies -8 by three, feeds -8 into the
subtraction and returns 60.

The candidate reads a stable snapshot of the XOR in both the first test
and the replayed multiplication. The current carry remains the source of
arithmetic and the actual return values. A late check verifies that a
selected fault at a path skipped by the original is unobserved.

The wrapping cases distinguish the product's sign from the entry XOR's sign. The positive XOR `0x55555555` produces -1, so it does not enter the mark 8 predecessor. The adjacent XOR `0x55555556` produces 2 and does enter that predecessor. The lower-bound carry also wraps when its predecessor decrements it.

All 14 candidate results match the independently checked DEX. The
baseline compiled and disagreed on 4 recorded behavior cases. The raw
control executes the original instructions with a recording mark model and
uses exact wrapped reverse subtraction in its local interpreter.
