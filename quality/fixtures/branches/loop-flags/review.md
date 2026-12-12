# Review of `LLoopFlags;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **word** sets the initial word to zero for negative x and one
  otherwise. With no iterations the initial word is returned. A positive
  bound evaluates 4 on the index even when the word starts at zero.
  Equality to x sets zero and the next test exits. A miss through the
  last iteration keeps one. A fault at 4 escapes without another call.
- **use** has the same comparison and early exit. Site 8 receives
  the initial word on the empty path, the selected zero on a break,
  or the carried word on exhaustion. A fault at 4 skips 8. In the
  candidate a Boolean may represent the header and an integer the body
  result. The conversions agree on both exits.
- **test** reverses the seed. A nonnegative x starts at zero and
  returns before 4. A negative x starts at one. The recorded nonnegative
  loop indices in the scenarios cannot produce that negative x at 4.
  Exhaustion returns one unless the selected fault escapes earlier.

These baseline compatibility cases expose different intermediate failures
when the header and selected value stop sharing a local.
