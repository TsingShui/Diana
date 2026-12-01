# Switch entry with a live accumulator

This authored fixture extends [the packed-switch discovery case](../branch-switch-packed/).
It uses a nonzero initial value and a sparse switch. Case 10 updates the value
and jumps to the original case 11 entry across the independent case 40 block.
Direct dispatch to case 11 keeps the initial value. Recording calls in both
arms can throw after updating their trace.

The selected definition is `LSwitchEntryAccumulator;->choose(I)I` at
`e0:l0:c0:m0`. The Smali payload maps key 10 to `:head` and key 11 to
`:shared`. The block at `:head` reaches `:shared` without resetting `v0`.
`SwitchEntryEffects.mark(I)V` appends its event to the trace, then throws the
supplied failure only when its argument equals `throwAt`.

| Entry or fault | Result or exception | Trace from seed 7 |
| --- | --- | --- |
| 10 | 13 | 712 |
| 11 | 10 | 72 |
| 40 | 16 | 73 |
| Default | -1 | 74 |
| 10, fault at 1 | Supplied exception | 71 |
| 10, fault at 2 | Supplied exception | 712 |
| 11, fault at 2 | Supplied exception | 72 |

The two Smali files define the DEX input. The Java source includes a separate
test driver that initializes the recording helper and observes the method.
The fixture is independently authored.

## Prepare and check

The committed DEX was assembled with Smali 2.5.2 and OpenJDK 21 using API 24.

```sh
fixture=quality/fixtures/branches/switch-entry-accumulator
mkdir -p .cache/fixtures/switch-entry-accumulator
java -cp "$SMALI_CLASSPATH" org.jf.smali.Main assemble --api 24 \
  "$fixture/SwitchEntryAccumulator.smali" "$fixture/SwitchEntryEffects.smali" \
  -o .cache/fixtures/switch-entry-accumulator/classes.dex
```

Use the same prepared DEX with both executables. Pass the original locator
to `diana get-method` to inspect the source independently.

```sh
python3 quality/decbench run --binary target/debug/diana \
  --suite dex-switch-entry-accumulator
```

The probe substitutes the recovered selected method into the authored recording
model and compares executed outcomes with [the scenarios](scenarios.json).
All seven scenarios also agree with a bounded replay of the raw sparse switch
and its outgoing paths. The separate structure check compares the case-entry
flow against the authored switch. On baseline
`52c3e5c206be1127f1a10fa9d13de5da99a55164`, all seven
behavior scenarios pass and the structure check finds the shared tail duplicated.
The candidate with switch entry-copy placement and lexical case flow passes all
11 checks. In the earlier adjacent layout, an intermediate executable with case
placement but without lexical case flow produced 10 for key 10 instead of 13,
which the same scenarios detected.
