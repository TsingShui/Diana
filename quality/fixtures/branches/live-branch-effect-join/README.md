# Shared branch effect after reassignment

This independently authored Java and Smali fixture reduces a synthetic branch
sweep. The original method is `LLiveBranchEffectJoin;->route(II)I` at
`e0:l0:c0:m1`. The DEX declares `mark(I)V` as a native helper. The Java model
records the supplied mark argument, then optionally throws one supplied
exception instance. Each invocation starts with an empty recording.

Two original branches enter the block that records mark 4. The early branch
tests the incoming key against 1. The later branch tests the second value
against -1 after subtracting 3 from the key. Neither condition rechecks the
updated key. Mark 5 is the shared continuation. The return uses the current
key and value under signed 32-bit arithmetic. Baksmali confirmed both original
conditional branches target code unit `0x2a`, while the bypasses reach mark 5
at `0x30`.

| Key | Value | Fault at mark | Expected exit | Ordered marks |
| --- | --- | --- | --- | --- |
| 3 | 2 | Disabled | 2 | 0, 1, 2, 3, 4, 5 |
| 4 | -2 | Disabled | 9 | 0, 1, 2, 3, 5 |
| 3 | 2 | 4 | Supplied exception | 0, 1, 2, 3, 4 |
| 4 | -2 | 4 | 9 | 0, 1, 2, 3, 5 |
| 3 | 2 | 5 | Supplied exception | 0, 1, 2, 3, 4, 5 |
| 3 | 2 | 3 | Supplied exception | 0, 1, 2, 3 |
| 1 | 2 | Disabled | 9 | 0, 4, 5 |
| 0 | 2 | 4 | 2 | 0, 1, 2, 5 |
| 2 | -1 | Disabled | -12 | 0, 1, 2, 3, 4, 5 |
| 2 | -2 | Disabled | -13 | 0, 1, 2, 3, 5 |

## Prepare and reproduce

Prepared with Smali 2.5.2, API 24 and OpenJDK 21.0.13. Two local assemblies
produced the same DEX bytes. Set `SMALI_CLASSPATH` to the local Smali toolchain
and `DIANA_BASELINE` to the executable built from `1127a1ff233f6998cce31edb45c40131fdf65dff`.

```sh
fixture=quality/fixtures/branches/live-branch-effect-join
scratch=.cache/fixtures/live-branch-effect-join
mkdir -p "$scratch"
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  -o "$scratch/classes.dex" "$fixture/LiveBranchEffectJoin.smali" &&
  cp "$scratch/classes.dex" "$fixture/classes.dex"
java -cp "$SMALI_CLASSPATH" org.jf.baksmali.Main disassemble --api 24 \
  -o "$scratch/disassembled" "$fixture/classes.dex"
"$DIANA_BASELINE" get-method "$fixture/classes.dex" e0:l0:c0:m1
python3 quality/decbench run --binary "$DIANA_BASELINE" \
  --revision 1127a1ff233f6998cce31edb45c40131fdf65dff \
  --suite dex-live-branch-effect-join --output "$scratch/before.json"
```

The baseline report records five failing and five passing modeled scenarios.
The early comparisons reuse the key after the conditional assignment. For
key 3 this loses mark 4 and its fault. For key 4 it can add a mark and fault
that the original bypasses. The source control agrees with all ten authored
expectations. A separate scratch execution of the original DEX, with a local
`rsub-int/lit8` handler, also matched all ten.

The candidate built from the working tree based on `1127a1ff` passed all
ten modeled scenarios and the identity, publication, and diagnostics checks.
The tested executable was `diana-final` with SHA-256
`146fe3a995baa198f9fca2d1b78154899d53b606df8c457b848cc3568251e07a`.
Set `DIANA_CANDIDATE` to that executable to repeat the focused check.

```sh
python3 quality/decbench run --binary "$DIANA_CANDIDATE" \
  --revision '1127a1ff+branch-join-final' \
  --suite dex-live-branch-effect-join --output "$scratch/after.json"
```

[Written review](review.md)
