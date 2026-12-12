# Conditional writes observed by cleanup

This is a complexity challenge for [handler-inputs](../../exceptions/handler-inputs/).

The same incoming value and throwing test now interact with early
returns, a pending exception, or a call from the handler itself. One
cleanup runs after the catch and another can replace the pending fault.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[HandlerInputsNested.smali](HandlerInputsNested.smali) fixes the instructions.
[HandlerInputsNested.java](HandlerInputsNested.java) models those paths and supplies the recorder.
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

Site 13 must see y on success and minus one on the handled edge.
In the second method, site 6 must see the XOR if the comparison throws.
An earlier write can be visible before the first call in an arm only
when that call cannot observe it through the handler.

## Preparation and verification

The original owner is `LHandlerInputsNested;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/handler-inputs-nested
mkdir -p .cache/fixtures/handler-inputs-nested
stage=$(mktemp -d .cache/fixtures/handler-inputs-nested/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/HandlerInputsNested.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-handler-inputs-nested
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 22 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `observe(II)I` | 8 | 0 | 0 | 8 |
| `pending(II)I` | 8 | 0 | 0 | 8 |
| `arm(II)I` | 6 | 0 | 0 | 6 |

An intermediate checkout after cleanup recovery but before the
initialization motion fix failed `pending/test`. Site 6 received zero
when site 8 threw. The candidate supplies the XOR, minus two.

See the [path review](review.md) for the separate semantic judgment.
