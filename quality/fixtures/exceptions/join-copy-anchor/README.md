# One evaluation at a shared merge

The paired complexity challenge is [join-copy-rotation](../join-copy-rotation/).

Two normal predecessors transfer different values into a subtraction.
One structured occurrence of its block is only an edge-copy anchor.
A second selection there can overwrite a value used by the final sum.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[JoinCopyAnchor.smali](JoinCopyAnchor.smali) fixes the instructions.
[JoinCopyAnchor.java](JoinCopyAnchor.java) models those paths and supplies the recorder.

Each case starts with an empty log and a shared `IllegalArgumentException`.
The native `mark(t,v)` appends `t:v/` before testing bit t of the fault mask.
It throws that object on a selected bit, otherwise returning `3*v + t`.
Arithmetic wraps at 32 bits. `same-fault` requires object identity.
[scenarios.json](scenarios.json) gives every input, expected result and
ordered trace. The arguments are method name, x, y and mask.

Start with `z=x`. For `y == -1` add `mark(5,y)` to z. Otherwise replace
x with `x ^ mark(6,x)` and preserve the old x as z. Subtract z from x
once. Either fault skips the subtraction, flips bit zero of the original x
and leaves z unchanged. Return `21*x + 2*y + z`.

## Preparation and verification

The original owner is `LJoinCopyAnchor;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/join-copy-anchor
mkdir -p .cache/fixtures/join-copy-anchor
stage=$(mktemp -d .cache/fixtures/join-copy-anchor/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/JoinCopyAnchor.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-join-copy-anchor
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 6 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `evaluate(II)I` | 4 | 2 | 0 | 6 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `evaluate` | `rotate` | `192, 6:3/` | `201, 6:3/` |

See the [path review](review.md) for the separate semantic judgment.
