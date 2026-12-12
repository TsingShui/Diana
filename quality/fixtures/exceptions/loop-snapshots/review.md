# Review of `LLoopSnapshots;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **restore** keeps original x across three iterations. Nonnegative x
  takes the direct path and the difference is zero. Negative x calls
  11 and subtracts the original x from its result. On a selected fault
  the first term is x plus one, so every iteration produces one. The
  baseline reused this incremented value as the next original word.
- **rotate** uses the direct arm for x at least minus one. Below that
  threshold 11 either supplies the working value or transfers to 5,
  which consumes the preserved x. Every continuing iteration subtracts
  the result of 6 on the original word. A fault at 5 skips 6. A fault
  at 6 escapes after the selected arm. The candidate stages the working
  result separately from the word used on the backedge, including at
  the most negative input.
