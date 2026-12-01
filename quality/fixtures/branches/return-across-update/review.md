# Return operands across an update review

The original method reaches event 7 with a working value selected by the
earlier branches. It copies that value from `v0` to `v1`. When the working
value is negative, event 8 precedes an increment of `v0`. The terminal
calculation reads the updated `v0` and the saved `v1`. If event 7 or 8
throws, the recorder observes the event before the exception escapes.

Value recovery can express the preserved operand as an older SSA version of
`v0`. Both versions are then operands of the same return calculation. The
candidate gives the older and updated values separate source storage wherever
this unconditional arithmetic return needs both. The emitted return reads
those separate values, with no change to the calls or the escaping faults.

The paths for `(-5, 0)` and `(-6, 0)` return `-38` and `-50`
respectively, both with trace `701278`. The direct finish and immediate
return produce their original values and traces. The extreme negative
arguments exercise the original 32-bit arithmetic before the fault at
event 9. The eight executed recording-model scenarios agree with the review.
