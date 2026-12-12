# Cleanup inputs across nested handlers

This is a complexity challenge for [cleanup-results](../../exceptions/cleanup-results/).

The outer handler observes state from more than one entry. Some paths
arrive after the body updates a local, and others carry the original into
cleanup. The loop adds a conditional call before a common cleanup suffix.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[CleanupResultsNested.smali](CleanupResultsNested.smali) fixes the instructions.
[CleanupResultsNested.java](CleanupResultsNested.java) models those paths and supplies the recorder.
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

A failing call has no result to commit. Record the state before the
thrower on each path. Preserve normal updates when a later cleanup throws.
Evaluate the conditional prefix before the common suffix exactly once.

## Preparation and verification

The original owner is `LCleanupResultsNested;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/exceptions/cleanup-results-nested
mkdir -p .cache/fixtures/cleanup-results-nested
stage=$(mktemp -d .cache/fixtures/cleanup-results-nested/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/CleanupResultsNested.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-cleanup-results-nested
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 28 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `capture(II)I` | 4 | 2 | 0 | 6 |
| `adapter(II)I` | 5 | 2 | 0 | 7 |
| `split(II)I` | 8 | 0 | 0 | 8 |
| `suffix(II)I` | 5 | 2 | 0 | 7 |

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `capture` | `cleanup` | `0, 4:1/5:1/10:7/11:8/` | `0, 4:1/5:1/10:7/11:1/` |
| `adapter` | `after` | `230, 4:3/5:9/10:13/11:32/` | `259, 4:3/5:9/10:13/11:3/` |
| `suffix` | `conditional` | `0, 13:0/7:-13/16:0/` | `0, 13:0/7:-13/16:0/7:-13/` |

See the [path review](review.md) for the separate semantic judgment.
