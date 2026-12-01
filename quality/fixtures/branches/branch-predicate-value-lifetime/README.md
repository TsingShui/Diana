# Shared branch reads the original predicate value

The authored Smali selects `LPredicateValueLifetime;->route(II)I` at
`e0:l0:c0:m1`. The first comparison reads the result of XOR before the
other arm decrements it. That arm can still reach event 2 through the
independent comparison of the second argument.

For inputs `2, -2`, XOR yields `-4`. The first comparison is false,
event 1 runs, and the decremented value becomes `-5`. Event 2 remains
unreachable because the second argument is nonzero. The route returns
`-57` with trace `7013`. The recording helper can throw the supplied
exception at a selected event after recording it.

The Smali and Java model were independently authored for this fixture.
The committed input was assembled with Smali 2.5.2 and JDK 21 using API 24.
The probe substitutes the recovered selected method into the Java model
and compares its result, event order, and exception identity with
[the scenarios](scenarios.json).

```sh
python3 quality/decbench run --binary target/debug/diana \
  --suite dex-branch-predicate-value-lifetime
```

Baseline `52c3e5c2` incorrectly records event 2 for inputs `2, -2`.
Selecting a fault at event 2 in the same case also changes the baseline
outcome from a return into a throw.

The baseline passed 9 of 11 checks, and the candidate passed all 11 on the
same DEX. The eight expected scenarios also agree with a bounded raw DEX
replay of the assembled method, including the recorder's fault identity.
