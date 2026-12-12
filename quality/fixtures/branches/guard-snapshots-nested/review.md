# Review of `LGuardSnapshotsNested;`

All reviewed methods have prototype `(II)I`. The path review below relates
the Smali branches and protected sites to the recovered code under the
[recording model](README.md). The executed checks are reported separately.

- **handler** calls 7 then 8 before committing the addition to x.
  A fault there leaves x equal to z. A fault at 9 observes updated x
  and the original z. A fault at 2, 3 or 4 sees the new difference in z.
  Site 10 receives x minus z in each case and can throw independently.
- **split** saves the entry XOR. The first arm applies 4 and either
  replaces z by y or updates y using 5. The other arm optionally XORs
  y with x. The candidate retains both original comparison inputs
  across the repeated tests. The call at 11 controls the optional 12.
  With x zero and y equal to 1431655762 the wrapped return from 11 is
  one, so 12 executes. Its fault escapes. No arm reads an unassigned
  local in the candidate.
- **protectedPrefix** keeps 1 outside the catch. A fault at 8 or 9
  leaves the incoming iteration value of y. A fault at 11 or 12 uses
  the completed XOR. Site 13 sees that distinction. The baseline
  skipped the observable prefix on continuing iterations. The candidate
  preserves the parent order and the handler sees the correct update.
