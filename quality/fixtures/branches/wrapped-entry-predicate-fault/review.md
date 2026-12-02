# A fault after a decrement selected by a wrapped comparison review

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

The marked case `(-1,-1)` shows a separate effect discrepancy: the baseline reaches mark 4 after mark 12 and skips the shared mark 10. The candidate reaches mark 10 and returns -12 with the expected trace. The new mark's fault reaches the supplied exception object only on its own predecessor while the wrapped -1 multiplication result bypasses it.

All 14 candidate results match the independently checked DEX. The
baseline compiled and disagreed on 3 recorded behavior cases. The raw
control executes the original instructions with a recording mark model and
uses exact wrapped reverse subtraction in its local interpreter.
