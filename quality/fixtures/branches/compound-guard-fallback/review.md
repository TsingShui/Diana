# Compound guard with an unreachable fallback review

The original `LCompoundGuardFallback;->evaluate(II)I` records event 0 before
overwriting the carry. For low keys, event 7 runs before the multiplication of
the carry by three, and event 9 runs only for key 1. The return uses the
unchanged key and the carry -9. This includes key 3 at the branch boundary,
key 1 entering the shared event, and signed wrapping at the minimum integer.

For high keys, event 1 precedes a subtraction using the reset carry. The
comparison of -3 and -1 always enters event 4, whose normal continuation
computes `-3 - adjusted`. The succeeding comparison against 1 always enters
event 8. After event 8 returns, setting the carry to zero makes the return
independent of its incoming value. Event 9 then runs once. A fault from any
recorded mark terminates the path with that mark included. Selecting event 2
as a fault leaves the high path normal because event 2 lies on the untaken
side of the decisive comparison.

The frozen `diana-final` publication combines the decisive constant true
comparison with predicates from the unreachable fallback. It prints
`-3 != -1 || value == 4 && -3 <= -4` around the event 4 block, and reuses the
undeclared `value` in the condition for event 9. Java short-circuit execution
would omit those reads. The compiler still resolves names in both operand
expressions, and stops on both undeclared uses. That stops execution of the
recovered method in the model. The Java and independent raw DEX controls
agreed with all thirteen original outcomes and ordered effects. An executable
negative control changed the low-input guard from `< 4` to `<= 4`. It returned
35 for key 4 with events 0 and 7, and failed six scenarios covering the boundary
result, missing effects, and missing faults.

The candidate publishes a true guard around events 4 and 8 within the upper
arm. After the arithmetic, the upper arm records event 9 and returns through
the `i >= 4` branch. The lower path still records event 7, records event 9 only
for key 1, and applies the carry -9. The complete selected method compiles,
and the result, ordered marks, or supplied exception agree with all thirteen
scenarios. The separate short-circuit challenge checks that a prior effect
survives this pruning. [Challenge review](../effectful-compound-guard-fallback/review.md)
