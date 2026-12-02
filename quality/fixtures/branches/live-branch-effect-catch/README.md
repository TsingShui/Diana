# Live branch effect with a catch and rethrow

This repository-authored challenge extends [Live branch effect join](../live-branch-effect-join/).
The Java and Smali are derived from that repository fixture and carry the
repository's Apache 2.0 license. The selected subject is
`LLiveBranchEffectCatch;->route(II)I` at `e0:l0:c0:m1`.

The two early comparisons use the incoming key. A later block subtracts 3
from that key and tests the other value against -1 to reach the shared call.
The original predicates still describe the path after the key changes.
This challenge protects the shared `mark(4)` call with a typed handler. The
handler records `mark(6)` and rethrows the caught object. A skipped shared
call leaves the handler unreachable.

Disassembling the prepared DEX confirmed that both `if-eq` against 1 and
`if-ge` against -1 target code unit `0x2a`, the entry that loads argument 4.
The `if-eq` against 0 and the path that fails `if-ge` instead reach `0x30`,
the entry that loads argument 5. The `IllegalStateException` protection range
`[0x2c, 0x2f)` covers only the invocation taking argument 4. The handler at
`0x3a` stores the exception in `v3`, invokes `mark(6)`, then throws `v3`.

## Expected paths

Each scenario starts with an empty ordered trace and one supplied exception
object. The Java model of the native `mark(I)V` declaration appends its
argument before throwing that object if the argument equals `throwAt`.
`throwAt = -1` selects no event. The two method arguments and arithmetic are
signed Java `int` values. The model runs one invocation per process and
assumes no other exceptions.

| Key | Value | `throwAt` | Expected exit | Ordered events |
| ---: | ---: | ---: | --- | --- |
| 3 | 2 | -1 | return 2 | 0, 1, 2, 3, 4, 5 |
| 3 | 2 | 4 | throw the supplied object | 0, 1, 2, 3, 4, 6 |
| 4 | -2 | 4 | return 9 | 0, 1, 2, 3, 5 |
| 1 | 2 | 4 | throw the supplied object | 0, 4, 6 |
| 0 | 2 | 4 | return 2 | 0, 1, 2, 5 |
| 3 | 2 | 3 | throw the supplied object | 0, 1, 2, 3 |
| 3 | 2 | 5 | throw the supplied object | 0, 1, 2, 3, 4, 5 |
| 2 | -1 | -1 | return -12 | 0, 1, 2, 3, 4, 5 |

The first three scenarios distinguish the original and reassigned keys across
both normal and exceptional exits. The fault at event 5 checks preservation of
the earlier protected effect. Direct entry, original zero, an earlier fault,
and the inclusive threshold are compatibility checks. The [scenario file](scenarios.json)
supplies these outcomes to the Java model probe.

## Prepare and reproduce

The checked-in DEX was assembled twice with identical bytes using Smali 2.5.2,
API 24 and OpenJDK 21.0.13. Set `SMALI_CLASSPATH` to the local assembler and
its dependencies.

```sh
set -e
fixture=quality/fixtures/branches/live-branch-effect-catch
scratch=.cache/fixtures/live-branch-effect-catch
mkdir -p "$scratch"
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  -o "$scratch/classes.dex" "$fixture/LiveBranchEffectCatch.smali"
cp "$scratch/classes.dex" "$fixture/classes.dex"
```

Point `DIANA_BINARY` to the executable being evaluated and `DIANA_REVISION`
to its source revision. Use the same DEX for both runs.

```sh
"$DIANA_BINARY" get-method "$fixture/classes.dex" e0:l0:c0:m1
python3 quality/decbench run --binary "$DIANA_BINARY" --revision "$DIANA_REVISION" \
  --suite dex-live-branch-effect-catch --output "$scratch/report.json"
```

The frozen release executable `diana-release-joint-return`, revision
`1127a1ff233f6998cce31edb45c40131fdf65dff`, had four passing and four failing
behavior checks. It skipped event 4 with an unchanged result for `(3, 2, -1)`
and returned normally for `(3, 2, 4)`. It entered the catch spuriously for
`(4, -2, 4)` and skipped event 4 before the later fault at `(3, 2, 5)`.
The probe observed both the result or exception identity and the ordered
trace using the respective authored and recovered methods in the same helper
model. A separate scratch execution of the original DEX with a local
`rsub-int/lit8` handler matched all eight expectations.

The candidate built from the working tree based on `1127a1ff` passed all
eight modeled scenarios and the identity, publication, and diagnostics
checks. The tested executable was `diana-final` with SHA-256
`146fe3a995baa198f9fca2d1b78154899d53b606df8c457b848cc3568251e07a`.
The before/after check uses the candidate revision label
`1127a1ff+branch-join-final`. [Written review](review.md)
