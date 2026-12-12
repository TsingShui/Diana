# Incoming arguments across handler copies

The paired complexity challenge is [handler-inputs-nested](../../exceptions/handler-inputs-nested/).

The catch arm supplies a constant at a join. A parameter needed only
on the normal edge can disappear from the semantic uses before the
copies are placed. A second join selects a literal after a throwing test.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[HandlerInputs.smali](HandlerInputs.smali) fixes the instructions.
[HandlerInputs.java](HandlerInputs.java) models those paths and supplies the recorder.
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

A copy before a call must not write a parameter still needed on success.
The predicate itself can fail. In that case the handler sees the value
from before the comparison, even if both branches assign the local.

## Preparation and verification

The original owner is `LHandlerInputs;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/handler-inputs
mkdir -p .cache/fixtures/handler-inputs
stage=$(mktemp -d .cache/fixtures/handler-inputs/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/HandlerInputs.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-handler-inputs
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 16 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `keep(II)I` | 2 | 3 | 0 | 5 |
| `replace(II)I` | 3 | 2 | 0 | 5 |
| `predicate(II)I` | 5 | 1 | 0 | 6 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `keep` | `positive` | `21, 12:0/` | `0, 12:0/` |
| `replace` | `normal` | `308, 5:-1/8:3/` | `296, 5:-1/8:3/` |
| `predicate` | `early` | `1, 6:3/` | `-3, 6:3/` |

See the [path review](review.md) for the separate semantic judgment.
