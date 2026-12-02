# Path guard after reassignment review

The original `LPathGuardReassignedValue;->evaluate(II)I` chooses a region from
the wrapped difference computed before marks 1 and 4. In the region beginning
with mark 4, the XOR changes the carried value. The later comparison uses the
first input and reaches mark 11 for negative input. That block assigns -3 to
the carry and falls into mark 12.
Input 4 also reaches mark 12, through the branch after mark 10. The other
nonnegative inputs return after mark 10. The low-difference region goes
directly from mark 5 to mark 13 after clearing the first input.

The reviewed publication uses the changing carry in reconstructed predicates
after the XOR and the assignment of -3. At `(-5, 0)` the original difference
is 5 and the XOR result is -2. The recovered method skips marks 11 and 12,
returning -56 with `0/4/9/13`. At `(-5, -6)` the initial difference is -1
and the XOR is 4. The recovered method reaches mark 11 and then skips mark
12 when the carry becomes -3. At `(4, 3)` it skips mark 12 after mark 10,
returning 40 instead of -48. Those omissions also suppress the supplied
fault when an omitted mark was selected. All these recovered paths compile,
so the observed contradictions come from execution.

The integrated candidate saves the difference in `i4` before either region
runs. The reconstructed comparisons against -1 and -4 both read `i4`.
The XOR and the reset at mark 11 write `i3`, which supplies the return. On
the negative-input path the saved difference keeps both marks reachable,
and the input-4 path reaches mark 12 independently of the XOR sign. The
other nonnegative paths retain their direct return. All fifteen scenarios
agree with the authored Java and raw DEX expectations, including propagated
fault identity and integer wrapping. The sibling fixture adds a nested
reassignment to the reused predicate. [Challenge review](../path-guard-nested-reassigned-value/review.md)
