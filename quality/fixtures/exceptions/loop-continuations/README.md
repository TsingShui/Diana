# Shared updates after loop exits and catches

The paired complexity challenge is [switch-continuations](../../branches/switch-continuations/).

One loop joins a handler and an ordinary arm at an update. Another
carries the old value into a conditional break. A third tests an integer
XOR and carries its result back into the original argument register.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[LoopContinuations.smali](LoopContinuations.smali) fixes the instructions.
[LoopContinuations.java](LoopContinuations.java) models those paths and supplies the recorder.
The initial assembly came from the authored method bodies with a native
recorder, compiled without debug information for Android API 24. The test
driver and the implicit constructor are absent from the assembled DEX.

Each case starts with an empty log and a shared `IllegalArgumentException`.
The native `mark(t,v)` appends `t:v/` before testing bit t of the fault mask.
It throws that object on a selected bit, otherwise returning `3*v + t`.
Arithmetic wraps at 32 bits. `same-fault` requires object identity.
The recorder stops a runaway test after its log exceeds 512 characters.
All expected traces fit within that bound.
[scenarios.json](scenarios.json) gives every input, expected result and
ordered trace. The arguments are method name, x, y and mask.

The handler and ordinary paths must finish the same iteration. Preserve
the previous value across a break. Treat an integer input as a full word
even if all later assignments use bitwise operations or zero.

## Preparation and verification

The original owner is `LLoopContinuations;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/loop-continuations
mkdir -p .cache/fixtures/loop-continuations
stage=$(mktemp -d .cache/fixtures/loop-continuations/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/LoopContinuations.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-loop-continuations
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 22 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `rejoin(II)I` | 4 | 2 | 1 | 7 |
| `previous(II)I` | 4 | 4 | 0 | 8 |
| `integer(II)I` | 0 | 0 | 7 | 7 |

The unchecked baseline body contained integer and Boolean operands in the same comparison.
The recorder could not execute it.

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `rejoin` | `inner` | `110, 1:0/7:3/11:-1/7:3/7:3/11:-1/5:17/6:16/` | `14, 1:0/7:3/11:-1/7:3/7:3/11:-1/7:3/7:3/11:-1/7:3/5:1/6:0/` |
| `previous` | `break` | `-5, 1:1/3:3/` | `-6, 1:1/3:3/` |

See the [path review](review.md) for the separate semantic judgment.
