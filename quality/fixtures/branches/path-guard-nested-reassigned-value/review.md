# Nested reassignment before a shared guard review

The selected `LPathGuardNestedReassignedValue;->evaluate(II)I` computes
its first comparison from `incomingCarry - 3`. That comparison selects
the original input or the input plus 3. Only the latter path can reach
mark 2, and only when the adjusted input is at least 4. Mark 2 records
before subtracting the adjusted input from the carry. The two predecessor
paths then call mark 3, invert the current carry by subtracting it from 1,
and call mark 4. The optional mark 5 and returned numeric value use the
input selected on the original path. The returned carry includes the
inversion and any earlier nested subtraction.

The baseline projection first tests the correct carry version. After mark 3
it inverts the carry and uses the overwritten variable in the reconstructed
selection of the input. For `(-5, 0)`, the adjusted input -2 is lost and the
trace still includes mark 5, with result -51 instead of -18. For `(-3, 2)`,
the adjusted input zero should bypass mark 5. The projection instead takes
the original input -3, records an extra mark 5, and either returns -31 or
throws the selected exception from that mark. At the upper integer boundary,
an adjusted input that should wrap to a negative value instead bypasses
mark 5. An incoming carry at the lower integer boundary tests the other
direction of the error. The original comparison bypasses the input update,
but the inverted carry in the projection selects the local's initial
placeholder value zero.

The integrated candidate saves the pre-branch carry in a separate local. The original
comparison and reconstructed input selection use that saved value, and
the updates continue to use the mutable carry. This preserves the nested
mark 2 threshold and the joined effect sequence with either incoming path.
The guarded comparison of the adjusted input against 1 also remains
unreachable when its predecessor requires an input of at least 4.

All fifteen candidate Java executions agree with the original return or
exception identity and ordered effects, including faults before the nested
subtraction and after the common join. The baseline compiled and exposed
eight result, effect, or fault mismatches on these same scenarios. The
in-memory DEX controls for the generated and isolated methods agree with
the independent expected outcomes.
