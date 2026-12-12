# Review of `LCleanupResults;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **afterLoop** takes the break before 5 for zero and otherwise
  calls 5 three times. Both exits run 6 and pass x minus its result to 11.
  The returned subtraction now follows the finally. If 5 fails the
  pending failure resumes after 11 unless 6 or 11 itself throws.
- **escapingWrite** adds the result of 9 on success. When 9 throws,
  the catch-all retains the original y. The candidate separates those
  writes and runs 10 on either path. A failure of 10 reaches the outer
  catch with the corresponding y. The final call to 3 can escape.
- **rethrow** changes z to its XOR with three before 14 on both
  paths. A pending failure from 7 and a failure at 14 both select 16
  when x exceeds that changed value and 17 otherwise. Those calls can
  escape. An intermediate build lost the update on the rethrow path.
- **reset** reaches 12 only after 3 has succeeded. Both 8 and 12
  can fail. On any caught failure the return is zero, even if x had
  already received the result of the XOR. The earlier initialization
  to zero cannot make this later reset redundant.
