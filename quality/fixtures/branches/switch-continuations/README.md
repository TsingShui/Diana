# Shared updates with switch fallthrough

This is a complexity challenge for [loop-continuations](../../exceptions/loop-continuations/).

Several switch entries reach a suffix through different register
rotations. The same physical blocks can appear in several displayed arms.
A fourth case places the switch ahead of an exceptional loop update.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[SwitchContinuations.smali](SwitchContinuations.smali) fixes the instructions.
[SwitchContinuations.java](SwitchContinuations.java) models those paths and supplies the recorder.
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

All entries that reach a suffix need its ordered copies. Earlier reads
must still use their incoming words. A continue leaves the switch and
advances the loop once, skipping the protected operation for that round.

## Preparation and verification

The original owner is `LSwitchContinuations;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/switch-continuations
mkdir -p .cache/fixtures/switch-continuations
stage=$(mktemp -d .cache/fixtures/switch-continuations/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/SwitchContinuations.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-switch-continuations
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 32 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `oldWord(II)I` | 4 | 5 | 0 | 9 |
| `rotate(II)I` | 9 | 0 | 0 | 9 |
| `beforeUpdate(II)I` | 6 | 1 | 0 | 7 |
| `nestedJoin(II)I` | 7 | 0 | 0 | 7 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `oldWord` | `all` | `-129, 5:0/6:-1/7:8/11:31/8:8/13:63/` | `-323, 5:0/6:-1/7:8/11:31/8:8/13:63/` |
| `beforeUpdate` | `break` | `1, 4:1/1:0/` | `46, 4:1/5:3/8:1/1:15/` |

See the [path review](review.md) for the separate semantic judgment.
