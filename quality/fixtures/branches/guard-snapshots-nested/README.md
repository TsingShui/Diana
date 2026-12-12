# Repeated comparisons inside a protected loop

This is a complexity challenge for [guard-snapshots](../../branches/guard-snapshots/).

The number and value selected by the guard are now visible to a catch.
A second method merges several conditional assignments. The loop adds
a handler that reads the word changed by its short-circuit prefix.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[GuardSnapshotsNested.smali](GuardSnapshotsNested.smali) fixes the instructions.
[GuardSnapshotsNested.java](GuardSnapshotsNested.java) models those paths and supplies the recorder.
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

Keep the original comparison inputs until their final read. Enter the
catch with the last successful update and never replay the operand that
threw. A call made before the protected interval must stay outside it.

## Preparation and verification

The original owner is `LGuardSnapshotsNested;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/guard-snapshots-nested
mkdir -p .cache/fixtures/guard-snapshots-nested
stage=$(mktemp -d .cache/fixtures/guard-snapshots-nested/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/GuardSnapshotsNested.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-guard-snapshots-nested
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 28 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `handler(II)I` | 8 | 0 | 0 | 8 |
| `split(II)I` | 11 | 0 | 0 | 11 |
| `protectedPrefix(II)I` | 4 | 5 | 0 | 9 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `protectedPrefix` | `normal` | `-155, 1:0/8:0/9:0/11:3/12:3/8:0/9:9/11:3/12:3/8:0/9:45/11:3/12:3/` | `-155, 1:0/8:0/9:0/12:3/8:0/9:9/12:3/8:0/9:45/12:3/` |

The baseline passed `handler` and `split`. An intermediate checkout
that split storage at every apparent merge left a self-reference in
`split`, so all eleven cases were unchecked there.

See the [path review](review.md) for the separate semantic judgment.
