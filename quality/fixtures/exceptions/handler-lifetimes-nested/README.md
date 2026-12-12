# Handler state under nested and competing effects

This is a complexity challenge for [handler-lifetimes](../handler-lifetimes/).

Each parent obligation gains an additional interaction, including nested
invocations, two result arguments, a second throwing read at a join, and
cleanup after a changed register. A compatibility case combines a
conditional argument and a final multiplication.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[HandlerLifetimesNested.smali](HandlerLifetimesNested.smali) fixes the instructions.
[HandlerLifetimesNested.java](HandlerLifetimesNested.java) models those paths and supplies the recorder.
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
| `commit` | Evaluate 5. Normal execution keeps x plus two in x while complementing that word in z. A fault reaches 8 with original x. Weight the resulting words by 21, 2 and 1. |
| `relay` | When y is at most x, subtract 2's result before copying the updated y into z. A catch computes z through 1, 8 and 11 using the old y. The common tail calls 2 and 3. |
| `once` | Choose 7 then 8 or site 10 from the initial XOR. Site 11 receives the completed x, and 13 runs only if x differs from the XOR. A fault updates z at 14 without repeating the chosen arm. |
| `protectedRead` | Update y through 4 or x through 5. Site 1 observes the original XOR, 2 observes current y, and cleanup at 6 observes current x on both exits. |
| `landing` | Retain the parent's selection. Call 1 with current x and then 2 with current z. The pending sum and any exception go through the same ordered 6, 7 and 8 cleanup. |
| `snapshot` | Preserve the parent's state when site 9 runs before 6. A fault at either site transfers to 7 with the same prior writes. |
| `throwingJoin` | Set z from 7 or update x through 8. Choose 10 or 11 by equality of z and y. Only assign the product to x after site 12 returns. Catch retains the current x, y and z. |

Every operation uses the latest completed assignment on its own path. An
exception inside a catch or cleanup escapes.

## Preparation and verification

The original owner is `LHandlerLifetimesNested;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/handler-lifetimes-nested
mkdir -p .cache/fixtures/handler-lifetimes-nested
stage=$(mktemp -d .cache/fixtures/handler-lifetimes-nested/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/HandlerLifetimesNested.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-handler-lifetimes-nested
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 53 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `commit(II)I` | 2 | 3 | 0 | 5 |
| `relay(II)I` | 5 | 3 | 0 | 8 |
| `once(II)I` | 2 | 6 | 0 | 8 |
| `protectedRead(II)I` | 2 | 6 | 0 | 8 |
| `landing(II)I` | 4 | 4 | 0 | 8 |
| `throwingJoin(II)I` | 7 | 0 | 0 | 7 |
| `snapshot(II)I` | 7 | 2 | 0 | 9 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `commit` | `normal` | `39, 5:0/` | `-66, 5:0/` |
| `relay` | `take` | `-13, 2:0/2:-3/3:-3/` | `-4, 2:0/2:-3/3:0/` |
| `once` | `other` | `-12, 10:-1/11:3/13:3/` | `-116, 10:-1/7:3/8:16/11:56/13:3/` |
| `protectedRead` | `greater` | `-6, 5:3/1:-2/2:-1/6:16/` | `-51, 5:3/1:-17/2:-1/6:16/` |
| `landing` | `positive` | `48, 4:3/1:1/2:14/6:3/7:15/8:14/` | `15, 4:3/1:1/2:3/6:3/7:15/8:3/` |
| `snapshot` | `inner-fault` | `18, 3:3/9:5/7:4/` | `13, 3:3/9:5/7:4/` |

See the [path review](review.md) for the separate semantic judgment.
