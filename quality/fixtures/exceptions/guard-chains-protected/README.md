# Conditional joins under a catch or finally

This is a complexity challenge for [guard-chains](../../branches/guard-chains/).

The earlier comparisons enclose throwing calls. A repeated condition
selects an argument inside another call, or a later branch reaches a
return through shared cleanup. The operands may be swapped.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[GuardChainsProtected.smali](GuardChainsProtected.smali) fixes the instructions.
[GuardChainsProtected.java](GuardChainsProtected.java) models those paths and supplies the recorder.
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

Retain the observable calls before an implied comparison. Ignore an
unreachable arm without leaving a read of its unassigned result. Keep
the same cleanup argument on early returns, faults and normal exits.

## Preparation and verification

The original owner is `LGuardChainsProtected;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/guard-chains-protected
mkdir -p .cache/fixtures/guard-chains-protected
stage=$(mktemp -d .cache/fixtures/guard-chains-protected/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/GuardChainsProtected.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-guard-chains-protected
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. An independent interpreter
also checked the authored model against the original DEX instructions. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 29 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `compose(II)I` | 0 | 0 | 9 | 9 |
| `reversed(II)I` | 10 | 1 | 0 | 11 |
| `alternative(II)I` | 9 | 0 | 0 | 9 |

The unchecked baseline body contained a reference to an undefined value.
The recorder could not execute it.

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `reversed` | `late-hit` | `954437437, 3:954437176/15:954437176/16:1/` | `260, 3:954437176/15:954437176/16:1/` |

An intermediate checkout before the compound selection and comparison
chain fixes left undefined values in all three methods. The baseline
also returned 260 instead of 954437437 on `reversed/late-hit` despite
matching the calls and their arguments.

See the [path review](review.md) for the separate semantic judgment.
