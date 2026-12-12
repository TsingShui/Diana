# A normal result and a handler assignment across cleanup

The paired complexity challenge is [cleanup-copies-nested](../../exceptions/cleanup-copies-nested/).

A direct landing can retain a normal assignment even though the
normalized control graph also represents it as a handler adapter. The
last method has an unreachable first protected call and a live suffix.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[CleanupCopies.smali](CleanupCopies.smali) fixes the instructions.
[CleanupCopies.java](CleanupCopies.java) models those paths and supplies the recorder.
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

A normal result must survive the finally. Only the selected catch can
replace it. If the encoded range start disappears, the remaining protected
sites still have their original handler. An outer catch covering the
implicit rethrow must also see the original body fault.

## Preparation and verification

The original owner is `LCleanupCopies;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/cleanup-copies
mkdir -p .cache/fixtures/cleanup-copies
stage=$(mktemp -d .cache/fixtures/cleanup-copies/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/CleanupCopies.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-cleanup-copies
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 27 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `compare(II)I` | 5 | 1 | 0 | 6 |
| `reset(II)I` | 6 | 0 | 0 | 6 |
| `commit(II)I` | 6 | 1 | 0 | 7 |
| `emptyEntry(II)I` | 8 | 0 | 0 | 8 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `compare` | `less` | `1, 4:9/9:9/` | `0, 4:9/9:9/` |
| `commit` | `negative` | `-3, 3:-3/4:-3/5:0/9:-3/` | `3, 3:-3/4:-3/5:0/9:-3/` |

An intermediate checkout that removed a dead try entry failed all
eight `emptyEntry` cases. Recovering the range from a remaining protected
block fixed seven. The body fault was still escaping past a catch placed
inside the finally. Keeping the receiver of the rethrow outside the
inner region fixed that last path.

See the [path review](review.md) for the separate semantic judgment.
