# Constant guard review

The selected member `LConstantGuardLocal;->evaluate(II)I` has two reachable
paths to the shared return. For negative inputs, the branch at code unit 11
enters the tail after event 0. For zero and positive inputs, event 1 runs before
the constant guard at code unit 21 also enters the tail. Event 0, event 1 when
reached, and tail event 4 can throw the original supplied exception. Appending
the event first makes their order observable even when evaluation ends before
the return.

Every reachable return uses the unmodified first input. The second input is
reset to zero, so the path with negation and events 2 and 3 never contributes
an incoming value or effects. Both extreme integer inputs demonstrate that
the final multiply uses signed 32-bit arithmetic.

The release publication examined here recovers the required event prefix and
tail. Its return expression chooses between `i` and an undeclared `value`
using `i < 0 || 0 != -1`. The selector always chooses `i` on this input.
The recovered expression introduces an identifier with no local binding, and
javac reports `cannot find symbol` at the return. Diana reports no recovery
issue for the method.

The tested pre-repair executable at revision `1127a1ff` was the DecBench campaign release
`diana-release-joint-return`, SHA-256
`2cfb9fa912b0210d4bd151395f38783021d46e96fd0997eed7f81fb900b7237a`.
The prepared DEX SHA-256 was
`d90f2984d08c766e0d99c501f307e32a5a642daed011ce9c74409e74475838ed`.
Identity, publication availability and Diana diagnostics checks passed. The
explicit compilability check failed. The nine recovered Java behaviors remain
unevaluated because compilation stopped the model. The raw DEX control and
the authored Java recording model agreed on all nine independent expectations.
The frozen release build at revision `52c3e5c2` produced the same failure.
A hand-written binding control using the original first argument passed all
nine checks. Changing its guard from inclusive to exclusive kept the body
compilable and failed the zero-input effect-order check.

The candidate recovers the branch as `i >= 0` between marks 0 and 4
and returns `i * 11 + 0`. The branch covers zero as well as positive input,
and each reachable exit uses the same bound input. The constant reset
excludes the negated input path from the return. Mark 0 still precedes the
optional mark 1 and the tail mark 4. The candidate publication compiled and
preserved the wrapped results, ordered effects, and supplied exception
identity in all nine scenarios.
