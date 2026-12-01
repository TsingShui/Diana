# Return reads values on both sides of an update

The selected DEX method is `LReturnAcrossUpdate;->route(II)I` at
`e0:l0:c0:m1`. This independently authored reduction of a generated branch
case extends [the predicate lifetime challenge](../branch-shared-predicate-lifetimes/).
One route takes a merged value, saves it in a different register, updates the
original register, and returns an expression that reads both values.

For `(-5, 0)`, event 7 saves `-5` and event 8 precedes the increment to
`-3`. The return computes `-3 * 11 + -5 = -38`. Earlier recovery used the
new value twice and produced `-36`. The scenario set also covers another
saved value, stops before the copy or update, immediate return from the copy,
and the path through the later shared terminal.

The DEX was assembled with Smali 2.5.2 and JDK 21 using API 24. The probe
substitutes the recovered route into the authored Java recorder and checks
[the expected results, order, and fault identity](scenarios.json).

```sh
python3 quality/decbench run --binary target/debug/diana \
  --suite dex-return-across-update
```

The variant with the predicate lifetime repair alone still failed the two
saved-value scenarios. Preserving the simultaneous return operands passes all
eight modeled paths on the same DEX.
