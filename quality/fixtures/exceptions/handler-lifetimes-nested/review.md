# Review of `LHandlerLifetimesNested;`

These `(II)I` methods challenge the [parent](../handler-lifetimes/) with
additional consumers and throwing points. I compared the original DEX
and the candidate's Java-like publication path by path. The
[fixture record](README.md) reports the executions.

- **commit** calls 5 before either normal assignment can affect the
  handler. The normal result keeps the entry sum in one word and its
  complement in another. For zero inputs this gives 42 minus 3. The
  baseline used the complement twice. If 5 throws, 8 reads original x,
  the update affects y, and the original sum remains in z.
- **relay** bypasses the protected code when y exceeds x. Otherwise 2
  runs on zero before the subtraction. Both the XOR and the final site 3
  must see the resulting y. On a fault, 1, 8 and 11 compute z with
  original y. The common tail attempts 2 again, so selecting tag 2 also
  faults there if the handler completed. A selected fault in the handler
  prevents that second attempt.
- **once** selects 7 then 8 if x XOR y is less than y. Only the other
  arm calls 10. Site 11 reads the chosen x. Equality with the original
  XOR bypasses 13. The new y is committed only after this expression
  completes. On a fault, 14 replaces z and the candidate retains the last
  completed x and y. A fault at 14 escapes.
- **protectedRead** updates y with site 4 for y at least x and updates
  x through 5 otherwise. Site 1 takes the initial XOR and site 2 takes
  the current y. For (1,-1) the saved x becomes 16 while the first
  argument stays minus two. Cleanup through 6 reads entry x for a failed
  update and current x for either return-operand fault. It can replace
  the pending outcome.
- **landing** keeps the original selection and adds site 2 after 1.
  Both site 2 and cleanup site 8 read the same selected z. A fault at
  1 skips 2. Either result fault still runs cleanup with 6 before 7
  before 8. A fault at 6 or 7 prevents the later effects. Normal cleanup
  resumes the pending sum or rethrows the original exception.
- **snapshot** saves both completed words before 9. If 9 throws, 6 is
  skipped. If 6 throws, its input is the result of 9. Both transfers
  reach 7 with the same saved state. Early faults at 3 and 4 use the
  original y and z. In the doubled arm with (4,3), z remains six across
  the transfer and the result is 18.
- **throwingJoin** preserves x and z if 7 or 8 fails. Otherwise it
  snapshots both words before the selected 10 or 11. Site 12 runs after
  that call and before writing the product to x. A failure there returns
  the pre-product sum. This is a compatibility control.

The shared helper object can identify a rethrow. The model cannot
distinguish two exceptions from the same helper object by identity alone,
so the ordered trace also records the site of each attempted call.
