# Original integer words at joins and repeated reads

The paired complexity challenge is [word-lifetimes-control](../word-lifetimes-control/).

The DEX selects integer words, rotates registers, reuses a comparison
for two arguments and carries values around a backedge. A live input
can remain necessary after a register has acquired a different meaning.

## Source and independent expectations

This is an original Apache-2.0 fixture reduced from synthetic Android code.
[WordLifetimes.smali](WordLifetimes.smali) fixes the instructions.
[WordLifetimes.java](WordLifetimes.java) models those paths and supplies the recorder.
The initial assembly came from the authored method bodies with a native
recorder, compiled without debug information for Android API 24. The test
driver and the implicit constructor are absent from the assembled DEX.

Each case starts with an empty log and a shared `IllegalArgumentException`.
The native `mark(t,v)` appends `t:v/` before testing bit t of the fault mask.
It throws that object on a selected bit, otherwise returning `3*v + t`.
Arithmetic wraps at 32 bits. `same-fault` requires object identity.
[scenarios.json](scenarios.json) gives every input, expected result and
ordered trace. The arguments are method name, x, y and mask.

| Method | Independent expectation |
| --- | --- |
| `entries` | Switch on the low two bits of x. Add site 8 to x, add x to y, or subtract y from x. Sum the current x and y with the original x plus two. |
| `carried` | For three iterations subtract the old x from y, then add the result of 5 followed by 6 to x. Return x minus y. |
| `swap` | Case 0 adds site 5 to y and retains old y. Case 1 adds the result of 7 followed by 8 to old y. The default complements old y. Sites 3 and 4 consume y and the retained or updated second word. |
| `words` | The XOR of a word with itself is integer zero. Return zero minus y below three, otherwise x minus y. |
| `implied` | Case 1 tests equality before site 8. Its inner inequality is impossible. Case 0 updates y through 7. The default computes x through 13. Compare old and current y before choosing 2 then 3 or only 4. |
| `oneTest` | Sites 7 and 8 run once before choosing the pair (9,3) or (10,0). Then run 11 and 4. |

An uncaught fault ends the current path immediately. The equality input in
`oneTest` relies on wrapping multiplication.

## Preparation and verification

The original owner is `LWordLifetimes;`. Append `->` and the full member
from the table below. [decbench.json](decbench.json) records the original
locators. Run from the checkout root with Apktool 3.0.3 and its bundled
Smali 3.0.9-dev at API 24, as used for this assembly.

```sh
set -eu
fixture=quality/fixtures/branches/word-lifetimes
mkdir -p .cache/fixtures/word-lifetimes
stage=$(mktemp -d .cache/fixtures/word-lifetimes/assembly.XXXXXX)
mkdir "$stage/smali"
cp "$fixture/WordLifetimes.smali" "$stage/smali/"
printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
apktool b --no-apk "$stage"
cp "$stage/build/apk/classes.dex" "$fixture/classes.dex"
dexdump -d "$fixture/classes.dex"
"$DIANA" get-class "$fixture/classes.dex" 'e0:l0:c0'
python3 quality/decbench run --binary "$DIANA" --suite dex-word-lifetimes
```

The DEX inspection and original member lookup confirmed the control flow
above. With OpenJDK 21, the source control and the recovered publication
ran separately against the same recorder. The baseline was `1dfa533d`
with the local return-trace query. The candidate was the same checkout
with the DEX recovery changes under review. Both used the same prepared
DEX. All 32 candidate scenarios passed, together with the identity,
publication and diagnostic checks. These tests did not run on ART.

| Member | Baseline pass | Baseline fail | Baseline unchecked | Candidate pass |
| --- | ---: | ---: | ---: | ---: |
| `entries(II)I` | 2 | 3 | 0 | 5 |
| `carried(II)I` | 2 | 3 | 0 | 5 |
| `swap(II)I` | 3 | 3 | 0 | 6 |
| `words(II)I` | 0 | 0 | 4 | 4 |
| `implied(II)I` | 0 | 0 | 7 | 7 |
| `oneTest(II)I` | 1 | 4 | 0 | 5 |

The baseline mixed integer and Boolean operands in `words` and left an
undefined value in `implied`. The recorder could not execute those bodies.
These are unmeasured observations, separate from result discrepancies.

Examples of measured differences follow. Each entry gives the result
and any recorded events.

| Method | Scenario | Expected and observed on candidate | Baseline |
| --- | --- | --- | --- |
| `entries` | `add` | `30, 8:3/` | `47, 8:3/` |
| `carried` | `zero` | `2583, 5:0/6:5/5:21/6:68/5:231/6:698/` | `4914, 5:0/6:5/5:21/6:68/5:231/6:698/` |
| `swap` | `swap` | `31, 5:1/3:8/4:0/` | `55, 5:1/3:8/4:8/` |
| `oneTest` | `unequal` | `7, 7:-1/8:0/10:0/11:0/4:1/` | `7, 7:-1/8:0/7:-1/8:0/10:0/11:0/4:1/` |

See the [path review](review.md) for the separate semantic judgment.
