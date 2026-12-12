# A guard before two arguments

The paired complexity challenge is [guard-prefix-catch](../guard-prefix-catch/).

An invoke feeds a conditional increment. Its result controls the last
argument of a later addition. Evaluating the first addend before the guard
changes the effect sequence even if both numeric results agree.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[GuardPrefix.smali](GuardPrefix.smali) fixes the instructions.
[GuardPrefix.java](GuardPrefix.java) models those paths and supplies the recorder.

Each case starts with an empty log and a shared `IllegalArgumentException`.
The native `mark(t,v)` appends `t:v/` before testing bit t of the fault mask.
It throws that object on a selected bit, otherwise returning `3*v + t`.
Arithmetic wraps at 32 bits. `same-fault` requires object identity.
[scenarios.json](scenarios.json) gives every input, expected result and
ordered trace. The arguments are key, value and mask.

Call `mark(1, key)` before any addend. Keep the second input if that call
exceeds it and add three otherwise. Return the sum of `mark(2, key)` and
`mark(3, adjusted)` in that order. The first reached fault escapes.

## Preparation and verification

The original owner is `LGuardPrefix;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/guard-prefix
mkdir -p .cache/fixtures/guard-prefix
stage=$(mktemp -d .cache/fixtures/guard-prefix/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/GuardPrefix.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-guard-prefix
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 8 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `evaluate(II)I` | 0 | 8 | 0 | 8 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `evaluate` | `keep` | `17, 1:1/2:1/3:3/` | `17, 2:1/1:1/3:3/` |

See the [path review](review.md) for the separate semantic judgment.
