# Review of `LLoopSnapshotsNested;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **late** skips 11 and 12 on the direct arm. On the other arm it
  calls 11 before the optional 12, which is taken for the negative
  inputs reaching that arm. Either fault takes 5 on minus one. The
  candidate then subtracts 6 on z and restores the original x. On the
  baseline the handler changed the word carried into the next iteration,
  changing both the final x term and the second subtraction.
- **carried** adds the counter to x for nonnegative z. The working y
  is the value before the addition, while 6 receives the new x. For
  negative z, 4 either returns normally or transfers to the XOR using
  5 on preserved x. The value at 6 is still x. With z equal to minus
  one the second completed subtraction leads to a break. A fault at
  either 5 or 6 escapes. Both exit computations use the last completed
  pair, including when the products wrap.
