# Path guard with an unreachable value fallback review

The original `LPathGuardFallback;->evaluate(II)I` records mark 0 and XORs its
inputs. A selector of 4 reaches marks 1, 2, and 3 in that order. The original
arithmetic after mark 1 cannot change the selector. Consequently its second
comparison reaches mark 2, which resets the accumulator before mark 3 sets it
to 2. The true `2 >= 1` comparison reaches the return with the original
selector 4. The returned value is 26 even when the earlier multiply wraps.

A selector other than 4 bypasses marks 1 through 4 and runs mark 5. The
original XOR and the scaled selector both contribute to the return. Every
fault from a recorded mark escapes with its recorded prefix and original
identity. A selected fault at mark 4 never occurs on either path. The two
integer-boundary scenarios exercise wrapped multiplication on the unequal path.

The frozen `diana-candidate` publication returns from the equal path after its
three marks. For the continuation after that return, the ternary
`i2 != 4 ? i2 : value` still contains a read from the unreachable selector
assignment. The continuation already implies that the selector differs from
4. Javac checks the alternative operand for its binding and rejects the
undeclared `value`. The recovered model cannot start execution. The raw DEX
trace and authored Java control agree on all thirteen cases. An executable
negative control changed the selector equality from `== 4` to `>= 4`. The
probe detects three resulting mismatches, including the missing mark 5 fault
for selector 5.

After the equal path returns, the candidate uses `i2` directly in the multiply
by -2. The direct operand is available throughout that continuation, where the
original selector comparison has already failed. The other return remains
inside the equal branch after marks 1, 2, and 3. Both returns use signed
32-bit arithmetic. The method compiles and all thirteen scenarios preserve
the expected result, mark order, and exception identity.
The shared continuation challenge applies the path facts in nested guards.
[Challenge review](../path-guard-effect-join/review.md)
