# Original words across a loop rotation

The paired complexity challenge is [loop-snapshots-nested](../../exceptions/loop-snapshots-nested/).

A handler updates the working value after a call. Two physical moves
then exchange registers. One source can be a loop header Phi whose only
definition in the recovered method is an incoming edge copy.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[LoopSnapshots.smali](LoopSnapshots.smali) fixes the instructions.
[LoopSnapshots.java](LoopSnapshots.java) models those paths and supplies the recorder.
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

Keep the pre-rotation word until the second move reads it. Each of
the three iterations starts from the carried word. A caught fault still
takes the normal post-handler update, and an uncaught fault stops there.

## Preparation and verification

The original owner is `LLoopSnapshots;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/loop-snapshots
mkdir -p .cache/fixtures/loop-snapshots
stage=$(mktemp -d .cache/fixtures/loop-snapshots/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/LoopSnapshots.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-loop-snapshots
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 12 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `restore(II)I` | 3 | 2 | 0 | 5 |
| `rotate(II)I` | 5 | 2 | 0 | 7 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `restore` | `caught` | `1, 11:-4/11:-4/11:-4/` | `3, 11:-4/11:-4/11:-4/` |
| `rotate` | `caught` | `-1, 11:-2/5:-2/6:-2/11:-2/5:-2/6:-2/11:-2/5:-2/6:-2/` | `1, 11:-2/5:-2/6:-2/11:-2/5:-1/6:-2/11:-2/5:-3/6:-2/` |

See the [path review](review.md) for the separate semantic judgment.
