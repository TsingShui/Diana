# Catch state at the original throwing instruction

The paired complexity challenge is [handler-lifetimes-nested](../handler-lifetimes-nested/).

The methods place joins before and after protected invokes. Moving a
throwing expression, dropping an edge value or overwriting a still-live
argument changes the values a handler or the normal continuation observes.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[HandlerLifetimes.smali](HandlerLifetimes.smali) fixes the instructions.
[HandlerLifetimes.java](HandlerLifetimes.java) models those paths and supplies the recorder.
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
| `commit` | Invoke 2 before subtracting the original y from x. A fault keeps both inputs and computes z through 9. Return x plus y plus z. |
| `snapshot` | Call 3, then either add 4 to y or double z. Call 6 with z minus one. A catch computes x through 7 and must see the completed y and z writes. Return (z XOR x) minus y. |
| `relay` | For nonzero y, multiply y by the result of 1. XOR the result into zero. A fault leaves z zero and y unchanged. Add y to the result of 2 on z. |
| `once` | Save x XOR y. Unless x and that word are both three, add 4 to x. Negate one result at 7. A fault resets x to y and retains the original XOR. |
| `protectedRead` | For negative x subtract 3 then 4 as nested calls from z, otherwise add 5 to y. Only x at least y reaches 8 then 9. A catch invokes 10 with original x. Return the last completed z. |
| `landing` | For x below minus one, update x through 5. Otherwise XOR y with the result of 4 or y itself. Return through 1. Cleanup calls 6, 7 and 8 in order and supplies current z to 8. |

A handler is outside its protected range. A later cleanup fault interrupts
the remaining cleanup and supersedes the pending outcome.

## Preparation and verification

The original owner is `LHandlerLifetimes;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/handler-lifetimes
mkdir -p .cache/fixtures/handler-lifetimes
stage=$(mktemp -d .cache/fixtures/handler-lifetimes/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/HandlerLifetimes.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-handler-lifetimes
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 38 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `commit(II)I` | 4 | 1 | 0 | 5 |
| `snapshot(II)I` | 7 | 1 | 0 | 8 |
| `relay(II)I` | 3 | 2 | 0 | 5 |
| `once(II)I` | 3 | 3 | 0 | 6 |
| `protectedRead(II)I` | 3 | 4 | 0 | 7 |
| `landing(II)I` | 5 | 2 | 0 | 7 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `commit` | `input-fault` | `13, 2:1/9:1/` | `12, 2:1/9:1/` |
| `snapshot` | `changed-z` | `18, 3:3/6:5/7:4/` | `13, 3:3/6:5/7:4/` |
| `relay` | `update` | `122, 1:3/2:30/` | `92, 1:3/2:30/` |
| `once` | `take` | `-18, 4:0/7:5/` | `-18, 4:0/7:5/7:5/` |
| `protectedRead` | `negative` | `-5, 3:-1/4:0/8:-1/9:5/` | `-5, 3:-1/4:0/8:-5/9:-7/` |
| `landing` | `positive` | `4, 4:3/1:1/6:3/7:15/8:14/` | `4, 4:3/1:1/6:3/7:15/8:3/` |

See the [path review](review.md) for the separate semantic judgment.
