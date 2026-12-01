# Shared predicate with an incoming Phi copy

This independently authored challenge extends
[the shared predicate discovery](../branch-predicate-value-lifetime/).
The selected method is `LSharedPredicateLifetimes;->route(II)I` at
`e0:l0:c0:m1`. Direct entry to the shared recording arm bypasses two
branches. The longer route may decrement the working value by three
before deciding whether to enter that arm. The shared arm and the final
return each receive values from several original predecessors.

The working value after the decrement can equal a value that would
select a different route on initial dispatch. The [scenarios](scenarios.json)
cover both directions, plus direct and bypass edges, an exception before the
copy, an exception inside the shared arm, and an unreachable selected fault.
The recorder appends each event before throwing the exact supplied exception.

The committed input was assembled with Smali 2.5.2 and JDK 21 using API 24.
The probe runs the Java model with the recovered method and checks the
result, event order, and exception identity.

```sh
python3 quality/decbench run --binary target/debug/diana \
  --suite dex-branch-shared-predicate-lifetimes
```

Baseline `52c3e5c2` can both skip a reachable event and execute an
unreachable event after the updated value crosses an earlier comparison.

The baseline passed 8 of 12 checks, and the candidate passed all 12 on the
same DEX. The nine expected scenarios also agree with a bounded raw DEX
replay of the assembled method.
