# Loop rotations with a second thrower and early exit

This is a complexity challenge for [loop-snapshots](../../exceptions/loop-snapshots/).

The rotation also occurs after a conditional second call. Another
method changes the carried word on one arm and can exit after two
iterations. The body, catch and next iteration use different snapshots.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[LoopSnapshotsNested.smali](LoopSnapshotsNested.smali) fixes the instructions.
[LoopSnapshotsNested.java](LoopSnapshotsNested.java) models those paths and supplies the recorder.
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

Entry to the catch must preserve the source of the rotation regardless
of which call throws. The post-handler operation sees the updated word
on the ordinary arithmetic arm. A break skips the next iteration.

## Preparation and verification

The original owner is `LLoopSnapshotsNested;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/loop-snapshots-nested
mkdir -p .cache/fixtures/loop-snapshots-nested
stage=$(mktemp -d .cache/fixtures/loop-snapshots-nested/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/LoopSnapshotsNested.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-loop-snapshots-nested
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 15 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `late(II)I` | 5 | 3 | 0 | 8 |
| `carried(II)I` | 4 | 3 | 0 | 7 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `late` | `first` | `-70, 11:-3/5:-1/6:-3/11:-3/5:-1/6:-3/11:-3/5:-1/6:-3/` | `-204, 11:-3/5:-1/6:-3/11:-3/5:-1/6:-3/11:-3/5:-1/6:-3/` |
| `carried` | `fault` | `-42, 4:-2/5:-2/6:-2/4:-2/5:-2/6:-2/4:-2/5:-2/6:-2/` | `683, 4:-2/5:-2/6:1/4:-2/5:1/6:9/4:-2/5:9/6:41/` |

See the [path review](review.md) for the separate semantic judgment.
