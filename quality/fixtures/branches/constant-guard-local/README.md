# Constant guard with a shared return

This repository-authored reduction uses only synthetic integer inputs and a
recording helper. The selected method is `LConstantGuardLocal;->evaluate(II)I`
at `e0:l0:c0:m0`. The Smali is the assembly input. The Java source explains the
same register and effect behavior and supplies the explicitly modeled helper.

The DEX copies both incoming words before calling `mark(0)`, then overwrites
the carry register with zero at code unit 7. At code unit 11 the negative-input
edge jumps to the shared tail at 41. The nonnegative edge calls `mark(1)`, then
takes the signed `if-ne` at 21 because zero differs from -1. The unreachable
edge contains calls 2 and 3 and a negated value for the return. The shared tail
calls `mark(4)` and returns the original first argument multiplied by 11 with
signed 32-bit wrapping.

Every scenario starts with an empty trace and one supplied exception.
`mark` records its argument before throwing that exception if the argument
matches the configured failure point. A value of -1 disables faults. The
ordered traces and expected results below are also recorded in
[`scenarios.json`](scenarios.json).

| Input | Incoming carry | Fail at | Result | Ordered marks |
| --- | --- | --- | --- | --- |
| -5 | 9 | 1 | -55 | 0, 4 |
| 0 | 0 | -1 | 0 | 0, 1, 4 |
| 3 | -1 | 2 | 33 | 0, 1, 4 |
| 3 | -1 | 3 | 33 | 0, 1, 4 |
| 2147483647 | 0 | -1 | 2147483637 | 0, 1, 4 |
| -2147483648 | 0 | -1 | -2147483648 | 0, 4 |
| 3 | -1 | 0 | Supplied exception | 0 |
| 3 | -1 | 1 | Supplied exception | 0, 1 |
| 3 | -1 | 4 | Supplied exception | 0, 1, 4 |

## Prepare and reproduce

The fixture was prepared twice with Smali 2.5.2 and OpenJDK 21.0.13 using API
24. Both assemblies produced the same bytes. Baksmali with code offsets
confirmed the reset, branches, and tail at the code units above.

```sh
fixture=quality/fixtures/branches/constant-guard-local
scratch=.cache/fixtures/constant-guard-local
mkdir -p "$scratch"
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  -o "$scratch/classes.dex" "$fixture/ConstantGuardLocal.smali"
java -cp "$SMALI_CLASSPATH" org.jf.baksmali.Main disassemble --code-offsets \
  -o "$scratch/disassembled" "$scratch/classes.dex"
"$DIANA_BASELINE" get-method "$fixture/classes.dex" e0:l0:c0:m0 --format json
python3 quality/decbench run --binary "$DIANA_BASELINE" \
  --revision 1127a1ff233f6998cce31edb45c40131fdf65dff \
  --suite dex-constant-guard-local --output "$scratch/report.json"
```

The pre-repair release executable at revision `1127a1ff` published the
selected method with no Diana diagnostics. The return referred to an undeclared
`value`. The probe reported a definite Java compilability failure and left
all nine recovered Java executions unchecked. The authored Java and raw DEX
controls agreed with all nine scenarios. This fixture requires its selected
Java projection to compile for independent execution in the supplied model.

The candidate built from the working tree based on `1127a1ff` passed
the compilability check, all nine modeled scenarios, and the three ordinary
identity, publication, and diagnostics checks. The tested executable was
`diana-final` with SHA-256
`146fe3a995baa198f9fca2d1b78154899d53b606df8c457b848cc3568251e07a`.
Set `DIANA_CANDIDATE` to that executable to repeat the focused check.

```sh
python3 quality/decbench run --binary "$DIANA_CANDIDATE" \
  --revision '1127a1ff+branch-join-final' \
  --suite dex-constant-guard-local --output "$scratch/after.json"
```

[Review](review.md)
