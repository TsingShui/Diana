# Effectful compound guard review

The original `LEffectfulCompoundGuardFallback;->evaluate(II)I` records mark 0
before splitting on the first input. Below 4 it records mark 7, multiplies the
carry by 3, and also records mark 9 when the first input equals 1. The second
argument does not reach a helper along this path.

At or above 4, mark 1 and the first arithmetic update precede `allow`. A true
helper result takes the mark 4 edge while a false result makes the decisive
comparison of -3 with -1. After mark 4 the method reverses the subtraction
from -3, records mark 8 and resets the carry to zero. Mark 9 precedes the
wrapped return. An exception at mark 1 prevents `allow`. A fault in `allow`
prevents both decision edges. Faults at marks 4 and 9 preserve the preceding
ordered effects and propagate the supplied exception.

The frozen `diana-final` publication evaluates and stores the helper result
before testing reconstructed disjunctions. Both disjunctions contain a
reference to `value` from the alternative after the decisive comparison.
The original false-helper path still takes the mark 4 edge because the carry
is -3. Javac checks the entire expression and reports that `value` has no
binding even though the earlier disjunct decides that path. This prevents an
execution comparison for the recovered method. The frozen executable SHA-256
was `146fe3a995baa198f9fca2d1b78154899d53b606df8c457b848cc3568251e07a`.

The original DEX control confirms that the true-helper trace passes branch
`0x18` and skips `0x1c`, while the false-helper trace visits both branches.
The helper fault escapes before either branch. The eleven original scenario
traces match the independent Java model. A separate compiling control puts
`carry != -1` before `allow(option)` and skips the call on every high path.
The probe detects all seven resulting trace or exception mismatches.

The candidate evaluates `allow` once after mark 1 and saves the result in
`condition`. Both reconstructed guards preserve the prefix as
`condition || true`. A false result still proceeds to mark 4. A fault in the
call still escapes before mark 4, and a low key bypasses the call. The saved
result is reused at the upper return without executing the helper again.
The complete method compiles. All eleven scenarios pass, including the original
exception identity and the ordered events surrounding the helper.
