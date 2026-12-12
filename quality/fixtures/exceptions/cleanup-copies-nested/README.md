# Shared cleanup, repeated arms and distinct handler inputs

This is a complexity challenge for [cleanup-copies](../../exceptions/cleanup-copies/).

Several calls can reach one catch through different register adapters.
A loop also duplicates a join in its two arms. One copy can become a
self-assignment even though the edge still carries a second live value.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[CleanupCopiesNested.smali](CleanupCopiesNested.smali) fixes the instructions.
[CleanupCopiesNested.java](CleanupCopiesNested.java) models those paths and supplies the recorder.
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

Keep updates at each original occurrence. Distinguish the value before a
throwing arithmetic operand from the value after the completed arithmetic.
A catch that covers a rethrow must also observe a fault raised inside the
body. A failing cleanup must not reenter its own first call.

## Preparation and verification

The original owner is `LCleanupCopiesNested;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/cleanup-copies-nested
mkdir -p .cache/fixtures/cleanup-copies-nested
stage=$(mktemp -d .cache/fixtures/cleanup-copies-nested/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/CleanupCopiesNested.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-cleanup-copies-nested
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 44 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `pending(II)I` | 5 | 5 | 0 | 10 |
| `paired(II)I` | 3 | 4 | 0 | 7 |
| `offset(II)I` | 4 | 4 | 0 | 8 |
| `dispatch(II)I` | 9 | 0 | 0 | 9 |
| `sharedEntry(II)I` | 10 | 0 | 0 | 10 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `pending` | `first` | `4, 3:0/13:-1/` | `0, 3:0/13:-1/` |
| `paired` | `normal` | `153, 7:0/14:0/9:0/7:14/14:14/9:9/7:56/14:56/9:36/` | `1, 7:0/14:0/9:1/7:0/9:12/7:0/9:45/` |
| `offset` | `first` | `112116, 7:0/14:0/15:14/9:0/7:57/14:57/15:185/9:9/7:570/14:570/15:1724/9:36/` | `146, 7:0/14:0/15:14/9:1/7:0/9:12/7:0/9:45/` |

An intermediate checkout that preserved every physical landing
assignment missed three early cleanup faults in `dispatch`. The same
checkout repeated cleanup on the two fault paths `sharedEntry/begin`
and `sharedEntry/tail`. The candidate distinguishes the shared
dispatch and verifies the envelope of the surviving protected code.

See the [path review](review.md) for the separate semantic judgment.
