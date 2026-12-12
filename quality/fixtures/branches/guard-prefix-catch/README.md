# A protected guard and nested arguments

This is a complexity challenge for [guard-prefix](../guard-prefix/).

The same guard and operand ordering now interact with an early bypass,
a consuming invocation and a typed handler. The protected range starts
at the guard and ends after the combining call.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[GuardPrefixCatch.smali](GuardPrefixCatch.smali) fixes the instructions.
[GuardPrefixCatch.java](GuardPrefixCatch.java) models those paths and supplies the recorder.

Each case starts with an empty log and a shared `IllegalArgumentException`.
The native `mark(t,v)` appends `t:v/` before testing bit t of the fault mask.
It throws that object on a selected bit, otherwise returning `3*v + t`.
Arithmetic wraps at 32 bits. `same-fault` requires object identity.
[scenarios.json](scenarios.json) gives every input, expected result and
ordered trace. The arguments are key, value and mask.

A negative key returns the input with no calls. Otherwise run the parent
guard and both arguments in order. The additional native `pair(a,b)` records
`5:a:b/`, throws on bit 5, and otherwise returns `11*a-b`. A fault at
1, 2, 3 or 5 transfers to `mark(4, key)`, whose own fault escapes.

## Preparation and verification

The original owner is `LGuardPrefixCatch;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/guard-prefix-catch
mkdir -p .cache/fixtures/guard-prefix-catch
stage=$(mktemp -d .cache/fixtures/guard-prefix-catch/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/GuardPrefixCatch.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-guard-prefix-catch
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 10 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `evaluate(II)I` | 1 | 9 | 0 | 10 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `evaluate` | `keep` | `43, 1:1/2:1/3:3/5:5:12/` | `43, 2:1/1:1/3:3/5:5:12/` |

See the [path review](review.md) for the separate semantic judgment.
