# Previously compared words across joins and loop exits

The paired complexity challenge is [guard-chains-protected](../../exceptions/guard-chains-protected/).

A loop tests its old x twice before committing an update. A second
comparison chain contains an intervening test of another pair. One return
selects its argument using the exit taken from the loop.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[GuardChains.smali](GuardChains.smali) fixes the instructions.
[GuardChains.java](GuardChains.java) models those paths and supplies the recorder.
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

Keep the guard operand until the last comparison on the current
iteration. Carry the new value across the backedge. A prior comparison
may force another comparison only when both words remain unchanged.

## Preparation and verification

The original owner is `LGuardChains;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/guard-chains
mkdir -p .cache/fixtures/guard-chains
stage=$(mktemp -d .cache/fixtures/guard-chains/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/GuardChains.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-guard-chains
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
| `continueOrBreak(II)I` | 4 | 2 | 0 | 6 |
| `guarded(II)I` | 7 | 2 | 0 | 9 |
| `intervening(II)I` | 5 | 0 | 0 | 5 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `continueOrBreak` | `next` | `7, 4:3/5:7/4:3/` | `7, 4:3/5:7/` |
| `guarded` | `next` | `117, 4:3/5:7/6:7/4:3/1:31/2:7/` | `117, 4:3/5:7/6:7/1:31/2:7/` |

See the [path review](review.md) for the separate semantic judgment.
