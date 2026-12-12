# Review of `LHandlerLifetimes;`

The reviewed members all have prototype `(II)I`. I traced the original
protected intervals and read the resulting statements and expressions
against the recording model. [Executed checks](README.md) are separate.

- **commit** first obtains the word from 2. The later subtraction can
  complete before the pure XORs without exposing it to a fault from 2.
  The catch sees both original inputs and XORs original y with the
  result of 9. For x equal to minus one and y equal to one this returns
  13. The baseline's early subtraction returned 12. Site 9 can itself
  escape.
- **snapshot** records original y and z before 3. If the comparison at
  3 or the comparison of x with y selects the update, site 4 must finish
  before changing y. Otherwise z doubles. The candidate refreshes both
  saved words before 6. An early failure therefore sees the originals,
  and a late failure sees the chosen update. Site 7 uses original x.
  If it returns, the result uses saved z and saved y.
- **relay** skips 1 at zero. A nonzero y is multiplied by the result of
  1. The same product reaches the XOR and the last addend, even though
  the XOR was specialized inside the branch. A failure leaves the XOR
  result zero and y unchanged. Site 2 lies after the catch. For y equal
  to three the product is 30, site 2 returns 92 and the sum is 122.
- **once** calls 4 unless both compared words equal three. The next
  operation invokes 7 exactly once with the resulting x. The candidate
  uses its negated value in the return. On either fault x becomes y and
  z remains the initial XOR. The baseline replayed 7 in the return.
- **protectedRead** uses 3 then 4 before subtracting from z on negative
  x. The other path calls 5 before adding to y. The comparison uses that
  y and passes it to 8 if x is at least y, then passes 8's result to 9.
  The saved z for the catch is separate from 8's input. Site 10 uses
  original x. Any failure there escapes.
- **landing** selects a replacement x through 5 below minus one. The
  other path computes z by XOR, with site 4 only for positive y.
  Faults before the replacement use the entry state. At 1 the selected
  z is already available for cleanup. Both exits call 6 with y, 7 with
  its returned word and 8 with z. A normal cleanup preserves the pending
  return or rethrows the caught object. A cleanup fault stops at its site.

Each distinct temporary used for exceptional state corresponds to a value
that must survive the next possible throw. I found no unresolved path
under the modeled operations.
