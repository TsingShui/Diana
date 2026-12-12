# A second register rotation after a merge

This is a complexity challenge for [join-copy-anchor](../join-copy-anchor/).

The merged words now rotate again after an increment. A throwing helper
in the handler consumes the pre-call state. A repeated merge after the
increment would overwrite the operand needed for the final XOR.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[JoinCopyRotation.smali](JoinCopyRotation.smali) fixes the instructions.
[JoinCopyRotation.java](JoinCopyRotation.java) models those paths and supplies the recorder.

Each case starts with an empty log and a shared `IllegalArgumentException`.
The native `mark(t,v)` appends `t:v/` before testing bit t of the fault mask.
It throws that object on a selected bit, otherwise returning `3*v + t`.
Arithmetic wraps at 32 bits. `same-fault` requires object identity.
[scenarios.json](scenarios.json) gives every input, expected result and
ordered trace. The arguments are method name, x, y and mask.

Start with `z=y`. For `y <= 3` set z to `y ^ y`. Otherwise replace y
with `3 - mark(5,z)` and retain z. Increment the chosen y on normal
completion. A fault at 5 skips the increment and computes
`y - mark(9,0)` using the incoming y. A fault at 9 escapes. Return
`(z ^ x) - y`.

## Preparation and verification

The original owner is `LJoinCopyRotation;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/join-copy-rotation
mkdir -p .cache/fixtures/join-copy-rotation
stage=$(mktemp -d .cache/fixtures/join-copy-rotation/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/JoinCopyRotation.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-join-copy-rotation
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 7 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `evaluate(II)I` | 2 | 5 | 0 | 7 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `evaluate` | `below` | `1` | `3` |

See the [path review](review.md) for the separate semantic judgment.
