# Comparison operands and observable prefixes

The paired complexity challenge is [guard-snapshots-nested](../../branches/guard-snapshots-nested/).

A call has two inputs selected by the same comparison. One branch
changes a register that the comparison reads. The loop adds a condition
whose right side is already true on entry.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[GuardSnapshots.smali](GuardSnapshots.smali) fixes the instructions.
[GuardSnapshots.java](GuardSnapshots.java) models those paths and supplies the recorder.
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

Use the original comparison for the site number and the argument.
A short-circuit result can be known before evaluation. Its left operand
still runs and its exception must propagate before any right-hand work.

## Preparation and verification

The original owner is `LGuardSnapshots;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/guard-snapshots
mkdir -p .cache/fixtures/guard-snapshots
stage=$(mktemp -d .cache/fixtures/guard-snapshots/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/GuardSnapshots.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-guard-snapshots
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 24 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `route(II)I` | 8 | 0 | 0 | 8 |
| `join(II)I` | 8 | 0 | 0 | 8 |
| `prefix(II)I` | 4 | 4 | 0 | 8 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `prefix` | `active` | `-155, 1:0/8:0/9:0/11:3/12:3/8:0/9:9/11:3/12:3/8:0/9:45/11:3/12:3/` | `-155, 1:0/8:0/9:0/12:3/8:0/9:9/12:3/8:0/9:45/12:3/` |

An intermediate checkout with guarded initializer motion but no
stability check for pure comparisons failed three `join` scenarios.
For the zero inputs, the final site was 2 instead of 4. The baseline
passed `join` and failed four `prefix` scenarios.

See the [path review](review.md) for the separate semantic judgment.
