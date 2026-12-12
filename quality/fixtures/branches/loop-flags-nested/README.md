# Integer flags across two exits and a nested loop

This is a complexity challenge for [loop-flags](../../branches/loop-flags/).

A second loop can clear the word and break to a common call. The
other two methods reverse the initial flag or route to a different
site before entering the loop. Both the argument and the site matter.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[LoopFlagsNested.smali](LoopFlagsNested.smali) fixes the instructions.
[LoopFlagsNested.java](LoopFlagsNested.java) models those paths and supplies the recorder.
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

The native helper `isBelow(v)` returns whether v is negative and has
no recorded effects or faults. In `probe` and `routed` an early return
chooses site 12. Reaching zero inside the loop must still choose site 8.
Preserve the numeric word at that call after the merge.

## Preparation and verification

The original owner is `LLoopFlagsNested;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/loop-flags-nested
mkdir -p .cache/fixtures/loop-flags-nested
stage=$(mktemp -d .cache/fixtures/loop-flags-nested/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/LoopFlagsNested.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-loop-flags-nested
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 20 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `probe(II)I` | 5 | 3 | 0 | 8 |
| `reverse(II)I` | 6 | 0 | 0 | 6 |
| `routed(II)I` | 6 | 0 | 0 | 6 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `probe` | `first` | `8, 4:0/8:0/` | `12, 4:0/12:0/` |

An intermediate checkout without type propagation failed to publish
these three bodies. After solving the join types, the six `routed`
scenarios remained unchecked because the integer argument was itself
used as a Boolean test.

See the [path review](review.md) for the separate semantic judgment.
