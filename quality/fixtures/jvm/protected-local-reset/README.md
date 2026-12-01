# JVM local resets in exception handlers

These independently authored cases preserve a local assignment when the
handler can receive the local after a protected write. The two methods are
`LProtectedReset;->run(I)I` at `j0:m1` and `LSiblingReset;->run(II)I` at
`j1:m1`. `SiblingReset` extends `ProtectedReset` with two typed handlers,
different updates to the same local, and a shared return.

OpenJDK 21.0.13 compiled both classes for Java 17 with debug information.
In both methods, `javap` confirms a protected range of bytes 2 through 27,
the write to the local at byte 7, the first handler at byte 31, and its
literal reset stored at byte 39. The sibling handler starts at byte 43,
stores its computed value at byte 51, and reaches the shared consumption
at byte 54. Both handler bodies lie outside the original protected range.

The recorder appends `event:value` before returning or throwing at a
selected event. Each scenario starts with an empty trace. Event 1 records the
value proposed for the protected write. If that call fails, the local still
has its initial zero. The normal `ProtectedReset` route records events 2 and 3
before the post-try observation at event 5. Its handler observes the current
local at event 4 before assigning zero. `SiblingReset` observes the value at
events 2 and 5, records the first handler's input at event 3, and records the
sibling's computed update at event 4.

| Scenario | Result and ordered events |
| --- | --- |
| Protected normal | `1` with `1:1,2:1,3:1,5:1` |
| Protected write fails | `0` with `1:1,4:0,5:0` |
| Protected event 2 or 3 fails | `0` with `1:1,2:1,4:1,5:0` or `1:1,2:0,3:1,4:1,5:0` |
| Protected handler or post-try observation fails | `argument-4` with `1:1,2:1,4:1` or `state-5` with `1:1,2:1,3:1,5:1` |
| Sibling case normal | `5` with `1:5,2:5,5:5` |
| Sibling case write or later operation fails into first handler | `0` with `1:5,3:0,5:0` or `1:5,2:5,3:5,5:0` |
| Sibling handler gets current or initial local | `5` with `1:-2,2:-2,4:5,5:5` or `7` with `1:5,4:7,5:7` |
| Either handler throws an exception the other handler handles in the try | `argument-3` with `1:5,2:5,3:5` or `state-4` with `1:-2,2:-2,4:5` |

The prepared JAR contains only the two subjects. The probe validates its bytes
against a separate authored compilation, runs the original classes against the
fixed expectations, and recompiles each recovered class with the unchanged
recorder. The original classes are absent from the recovered runtime classpath.

```sh
work=.cache/fixtures/protected-local-reset
python3 -B quality/decbench prepare --prepared "$work/prepared"
python3 -B quality/decbench run --prepared "$work/prepared" \
  --binary target/debug/diana --suite jvm-protected-local-reset \
  --output "$work/decbench.json"
```

The baseline at `52c3e5c2` passes 16 checks and fails three behavioral checks.
It preserves the handler observations but omits the reset after a successful
protected write. The candidate built from `52c3e5c2` with protected-flow
literal tracking passes all 19 checks on the same input. Its 13 behavioral
checks include both escaping handler exceptions and the untouched sibling
route. Comparison recovers three failures with unchanged coverage.
