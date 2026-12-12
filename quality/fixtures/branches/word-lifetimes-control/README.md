# Live words across handlers, loops and nested calls

This is a complexity challenge for [word-lifetimes](../word-lifetimes/).

These methods retain the parent computations while adding protection,
loop-carried rotations, contradictory nested comparisons and another
consumer after a shared test. Two compatibility controls check effects in
a short-circuit branch and across a typed catch.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[WordLifetimesControl.smali](WordLifetimesControl.smali) fixes the instructions.
[WordLifetimesControl.java](WordLifetimesControl.java) models those paths and supplies the recorder.
The initial assembly came from the authored method bodies with a native
recorder, compiled without debug information for Android API 24. The test
driver and the implicit constructor are absent from the assembled DEX.

Each case starts with an empty log and a shared `IllegalArgumentException`.
The native `mark(t,v)` appends `t:v/` before testing bit t of the fault mask.
It throws that object on a selected bit, otherwise returning `3*v + t`.
Arithmetic wraps at 32 bits. `same-fault` requires object identity.
[scenarios.json](scenarios.json) gives every input, expected result and
ordered trace. The arguments are method name, x, y and mask.

| Method | Independent expectation |
| --- | --- |
| `entries` | Site 3 selects an update to x via 4 or y via 5. Add the initial XOR to the two final words. Site 9 always sees the last completed y, even on a fault. |
| `carried` | Run 6 or 7 then 8 on each iteration, then install the result of 9. After three iterations, pass the original x plus two to 3 and y to 4. |
| `swap` | Preserve old y when updating z through 10. Otherwise increment y. Add 14 to z. On failure run 15 with the last y. Sites 7 and 8 consume the two results. |
| `words` | The loop emits three calls at 3 unless one throws. The return is the greater of the original x and one, XOR integer zero. |
| `implied` | When z exceeds x the inner test x less than z is true, so site 6 cannot execute. Otherwise call 4. Install minus one in z each round, then call 2 and 3. |
| `oneTest` | Keep one comparison using 7 and 8, one selected call, then 11, 12 and 4 with nested results. |
| `shortCircuit` | On the guarded path run 7 before the test at 3. Always reach 1 on normal completion. Site 2 is conditional. Sites 11 then 12 run only for a nonnegative selected value. |
| `caughtTest` | The comparison controls two argument words. A protected fault reaches 12 with old y. A complete arm calls 11 and returns through 4. |

Uncaught faults escape. A cleanup fault replaces a pending return or throw.

## Preparation and verification

The original owner is `LWordLifetimesControl;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/word-lifetimes-control
mkdir -p .cache/fixtures/word-lifetimes-control
stage=$(mktemp -d .cache/fixtures/word-lifetimes-control/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/WordLifetimesControl.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-word-lifetimes-control
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 52 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `entries(II)I` | 5 | 2 | 0 | 7 |
| `carried(II)I` | 2 | 4 | 0 | 6 |
| `swap(II)I` | 5 | 2 | 0 | 7 |
| `words(II)I` | 0 | 0 | 5 | 5 |
| `implied(II)I` | 0 | 0 | 5 | 5 |
| `shortCircuit(II)I` | 8 | 0 | 0 | 8 |
| `caughtTest(II)I` | 7 | 0 | 0 | 7 |
| `oneTest(II)I` | 2 | 5 | 0 | 7 |

The baseline mixed integer and Boolean operands in `words` and left an
undefined value in `implied`. The recorder could not execute those bodies.
These are unmeasured observations, separate from result discrepancies.

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `entries` | `right` | `40, 3:1/5:7/9:26/` | `62, 3:1/5:7/9:26/` |
| `carried` | `change-arm` | `13, 7:0/8:7/9:0/6:1/9:0/6:1/9:0/3:2/4:0/` | `40, 7:0/8:7/9:0/6:1/9:0/6:1/9:0/3:11/4:0/` |
| `swap` | `negative` | `12, 10:0/14:-1/7:-1/8:0/` | `-18, 10:0/14:-1/7:-11/8:0/` |
| `oneTest` | `unequal` | `-59, 7:-1/8:0/10:0/11:0/12:-11/4:-21/` | `-59, 7:-1/8:0/7:-1/8:0/10:0/11:0/12:-11/4:-21/` |

See the [path review](review.md) for the separate semantic judgment.
