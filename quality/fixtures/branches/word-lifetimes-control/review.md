# Review of `LWordLifetimesControl;`

I compared every `(II)I` body with the [parent](../word-lifetimes/)
invariant and its new control interactions. See the [fixture record](README.md)
for the independent executions.

- **entries** uses the value from 3 once. A value above x updates x with
  site 4. The other arm XORs y twice around site 5, leaving its result.
  Site 9 receives current y on success and original y if the update fails.
  The sum uses the original XOR, even after 9 returns. Its own fault
  supersedes either the pending return or the caught object.
- **carried** tests the current loop value. It evaluates 7 then 8 or
  only 6 and always installs the result of 9 on success. Only the next
  iteration reads this installed word. The original x still reaches
  site 3 plus two. In `change-arm`, site 3 receives 2.
- **swap** keeps old y through the subtraction involving site 10. For
  nonnegative inputs the increment applies to y while z retains its entry
  value. A failure at 10 leaves both unchanged. A failure at 14 retains
  whichever prior change completed. Site 15 reads the matching y. The
  common 7 then 8 tail receives updated y and z, in that order.
- **words** calls 3 in all three iterations for the supplied starting
  values. The retained original x controls the final return. The constant
  arm returns one XOR zero and the input arm returns x XOR zero. Only the
  latter can exceed one. A fault interrupts the loop.
- **implied** enters the addition under z greater than x. Even under
  the extra test against three, x greater than or equal to z is impossible.
  Removing site 6 leaves the same addition and preserves the separate
  site 4 path. Every normal backedge installs minus one. Sites 2 and 3
  read the final z and x.
- **oneTest** retains one pair of calls at 7 and 8. After choosing the
  argument pair, site 11 changes the input to 12 and its result is
  the input to 4. A fault at 12 prevents 4.
- **shortCircuit** skips 7 and 3 if either guard excludes the update.
  Otherwise site 7 precedes 3, the equality selects the original XOR
  or x, and subtraction completes before 1. Site 2 runs only if the
  value from 1 is smaller than z. A nonnegative result from 2 triggers
  11 then 12. All complete paths return zero.
- **caughtTest** prepares the handler's tag 12 before the protected
  computations. A fault preserves input y. Success installs the pair
  (4,1) after 11. The shared call lies outside the handler, so a fault
  there escapes.

The last two are compatibility controls. The temporary names obscure
some rotations, but the reachable reads, ordered calls and escape
boundaries agree under the model.
