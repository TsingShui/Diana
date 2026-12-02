# Repeated path guards before a shared effect sequence review

The original `LPathGuardEffectJoin;->evaluate(II)I` calls mark 0 before
overwriting the incoming carry. At input 4 and below, mark 1 precedes the
doubling of the carry from -1 to -2. The comparison against 1 skips mark 7
and goes directly to mark 11. Selecting a fault at mark 10 in the lower
path leaves the result -13 and the complete lower trace.

Above 4, mark 8 precedes a signed subtraction. Even when the subtraction
wraps, the next branch depends only on the carry -1 and enters mark 10.
The operand is overwritten before the return, which uses the carry -1.
Both prefixes converge on marks 11, 12, and 13, and each executed mark
records before any requested fault. Faults at upper marks 8 and 10 stop
the sequence before the shared block. A selected fault at a shared mark
retains the exact prefix of the route that reached it.

The baseline publication has two different compositions of the path fact.
The `i > 4` body retains `i > 4 ? i : value` as a subtraction operand, even
though its enclosing guard has already selected the first arm. In the block
for mark 10, the enclosing condition is `i <= 4 && false || i > 4 && i5 <= 4`.
Reaching the block therefore also implies `i > 4`. Its initializer contains
`i <= 4 && value <= 1 ? -2 : i5`, whose nested read is bypassed before it
can run. Javac resolves the names in both expressions and rejects both
undeclared uses. This challenge requires simplifying reads under the
repeated path facts while preserving the carry and fault ordering.

The raw DEX and Java controls agreed on all fourteen independently authored
scenarios. A separate compiling model reversed upper marks 8 and 10. The
probe detected seven mismatches, including unchanged numeric results with
reordered effects and earlier faults that suppressed the wrong prefix.

The candidate uses the input directly in the subtraction expression and
copies the upper carry directly before mark 10. In the upper arm the carry
is -1, which bypasses mark 9 and enters mark 10 after mark 8. The lower arm
keeps its carry -2 and reaches the shared marks after mark 1. Both routes
execute marks 11, 12, and 13 in order on a normal exit. A fault at any
selected mark still escapes with its original identity and the expected
prefix. The complete recovered method compiles and passes all fourteen
modeled scenarios.
