# Shared entries with a common dispatch effect

This authored JVM case challenges the original grouping in
[`SourceRecovery.classify`](../source-recovery/README.md). The new method uses
a dense switch, updates state before dispatch, and gives a separate case entry
the same return expression as the shared entry.

`Lfixture/jvm/SwitchEntry;->route(II)I` is `j0:m1` in the prepared debug class.
JDK 21.0.13 with the corpus's Java 17 target and debug metadata produces a
`tableswitch` at byte 14. Keys `0` and `2` select byte 40, key `1` selects byte
45, and default selects byte 50. The single write to `trace` is at byte 10.

| Input `(key, value)` | Return | Trace after this call from the previous row |
| --- | --- | --- |
| `(0, 10)` | `17` | `1` |
| `(2, -4)` | `3` | `13` |
| `(1, 10)` | `17` | `132` |
| `(3, 10)` | `42` | `1324` |

Start with `trace` at zero. `CheckSwitchEntry.java` executes the four calls
and checks their results and the final trace. The structure oracle separately
requires keys `0` and `2` to share an entry and key `1` to retain its own entry.

Prepare and run this suite from the repository root.

```sh
run=.cache/decbench/jvm-switch-entry
python3 quality/decbench --state "$run/state" prepare --prepared "$run/prepared"
python3 quality/decbench --state "$run/state" run --prepared "$run/prepared" \
  --suite jvm-shared-switch-entry --binary target/debug/diana
```

The original binary at `52c3e5c2` fails the structure check by emitting three
distinct case entries. The candidate with shared terminal continuation values
passes on the same class file.
