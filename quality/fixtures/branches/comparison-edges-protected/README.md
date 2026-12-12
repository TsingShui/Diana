# Comparisons across protected exits

This is a complexity challenge for [comparison-edges](../../branches/comparison-edges/).

Repeated or reversed comparisons guard an early return inside a try.
Two other bodies carry different versions of an argument across a normal
merge and an exceptional merge before reaching the same result.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[ComparisonEdgesProtected.smali](ComparisonEdgesProtected.smali) fixes the instructions.
[ComparisonEdgesProtected.java](ComparisonEdgesProtected.java) models those paths and supplies the recorder.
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

Keep the feasible early return, with cleanup in original order. A saved
handler value must not overwrite the selected ordinary result. The two
outcomes can require distinct assignments before the same throwing call.

## Preparation and verification

The original owner is `LComparisonEdgesProtected;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/comparison-edges-protected
mkdir -p .cache/fixtures/comparison-edges-protected
stage=$(mktemp -d .cache/fixtures/comparison-edges-protected/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/ComparisonEdgesProtected.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-comparison-edges-protected
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 29 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `unequal(II)I` | 0 | 0 | 9 | 9 |
| `swapped(II)I` | 7 | 0 | 0 | 7 |
| `handler(II)I` | 7 | 0 | 0 | 7 |
| `repeated(II)I` | 6 | 0 | 0 | 6 |

The unchecked baseline body contained a reference to an undefined value.
The recorder could not execute it.

See the [path review](review.md) for the separate semantic judgment.
