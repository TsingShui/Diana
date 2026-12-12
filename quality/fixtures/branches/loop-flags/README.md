# Boolean inputs carried through an integer join

The paired complexity challenge is [loop-flags-nested](../../branches/loop-flags-nested/).

A native Boolean result seeds a zero-or-one DEX word. A loop header
and a branch select values with the same register number. Depending on
allocation, the selected word can have its own local and type.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[LoopFlags.smali](LoopFlags.smali) fixes the instructions.
[LoopFlags.java](LoopFlags.java) models those paths and supplies the recorder.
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

The fixture also declares the native helper `isBelow(v)`. Its model
returns whether v is negative, records no event and never throws.
Keep zero and one in the integer domain at integer consumers. A local
declared as an integer needs an explicit comparison in the loop test.

## Preparation and verification

The original owner is `LLoopFlags;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/loop-flags
mkdir -p .cache/fixtures/loop-flags
stage=$(mktemp -d .cache/fixtures/loop-flags/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/LoopFlags.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-loop-flags
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 18 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `word(II)I` | 6 | 0 | 0 | 6 |
| `use(II)I` | 7 | 0 | 0 | 7 |
| `test(II)I` | 5 | 0 | 0 | 5 |

An intermediate checkout before type propagation lost both `word`
and `use` during recovery. After typing the selections, all five `test`
scenarios were still unchecked because a Boolean negation used an integer
local. Applying the storage type at each read resolved those cases.

See the [path review](review.md) for the separate semantic judgment.
