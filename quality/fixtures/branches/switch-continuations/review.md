# Review of `LSwitchContinuations;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **oldWord** saves original x plus two. Entry zero requires 5 and
  6 before 7. Entries zero and one compare 11 against updated x. On
  equality they skip the remaining suffix. Entry two starts at 8.
  Default calls 13. The returned sum still includes the saved word.
- **rotate** updates x through 3 only for entry zero. Entries zero
  and one set z to zero and can break before 4. Entry two starts with
  original z. Only nonpositive z together with positive x calls 8.
  Every exit passes selected x to 1. An intermediate build dropped the
  two dependent assignments on a repeated occurrence of the suffix.
- **beforeUpdate** compares the original XOR with decremented x.
  When entry zero updates x first, the saved XOR still uses the input.
  The break skips 5 and 8. Entry two starts at 5 and default at 8.
  The final call to 1 observes the selected y.
- **nestedJoin** initializes z through 1. Case one advances x and
  the counter and skips the protected part. Case zero calls 2 before
  that part. The other entries XOR y with x. The remaining routes
  agree with the shared update in `rejoin`, including the path where
  7 throws. This is a compatibility check with a second loop exit.
