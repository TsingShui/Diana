# Results produced during cleanup

The paired complexity challenge is [cleanup-results-nested](../../exceptions/cleanup-results-nested/).

A normal exit and a catch-all path contain cleanup instructions. The
result used after the protected interval can depend on the cleanup itself.
A second catch can also read a local set by a pure operation between calls.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[CleanupResults.smali](CleanupResults.smali) fixes the instructions.
[CleanupResults.java](CleanupResults.java) models those paths and supplies the recorder.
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

Preserve the distinction between computing a returned value before a
finally and using the result of a completed cleanup. The outer catch must
see the last completed write, including a reset to zero. An exception
leaving the inner region must run cleanup exactly once.

## Preparation and verification

The original owner is `LCleanupResults;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/cleanup-results
mkdir -p .cache/fixtures/cleanup-results
stage=$(mktemp -d .cache/fixtures/cleanup-results/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/CleanupResults.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-cleanup-results
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 25 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `afterLoop(II)I` | 4 | 3 | 0 | 7 |
| `escapingWrite(II)I` | 2 | 4 | 0 | 6 |
| `rethrow(II)I` | 6 | 0 | 0 | 6 |
| `reset(II)I` | 5 | 1 | 0 | 6 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `afterLoop` | `break` | `-6, 6:0/11:-6/` | `0, 6:0/11:-6/` |
| `escapingWrite` | `normal` | `63, 9:3/10:1/3:20/` | `9, 9:3/10:1/3:2/` |
| `reset` | `cleanup` | `0, 3:4/8:2/12:11/` | `12, 3:4/8:2/12:11/` |

See the [path review](review.md) for the separate semantic judgment.
