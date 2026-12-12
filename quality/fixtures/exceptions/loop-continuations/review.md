# Review of `LLoopContinuations;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **rejoin** initializes z with 1. Each iteration calls 7. If the
  old z is below the updated y, call 11 and then 12. Otherwise select x.
  A fault inside this interval selects x with the last completed y.
  All routes add y to the selection and increment the counter. A fault
  at 7 on every iteration must still reach 5 and 6 after three attempts.
  The recorder limits runaway output if a candidate skips the increment.
- **previous** starts with z equal to four. Each positive x takes
  the update through 8 and continues. For other inputs add x to z and
  test the sum against x. The break keeps old z for the y addend, and
  the updated z reaches 3. The candidate keeps both values live.
- **integer** assigns x XOR x to a full integer. Equality with y
  decides whether 11 runs. Its failure leaves z unchanged. The XOR with
  the result of 6 updates y on all completing iterations. The last
  expression skips 2 only on equality and evaluates 3 on both paths.
