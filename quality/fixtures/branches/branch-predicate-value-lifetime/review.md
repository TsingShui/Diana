# Predicate value lifetime review

The original method first records event 0 and computes the XOR. Its first
comparison reads that value before the path through event 1 decrements it.
Entering the shared arm through the second comparison depends only on the
second parameter. The return uses the current value after either route.

The recovered method stores the original XOR separately from the current
value. The first test and the later decision for the shared arm use the
original XOR. The decrement then updates the current value without changing
those decisions. When the right parameter is zero, it independently enables
the shared arm. The return's conditional expressions select the correct
original or decremented value on each route.

For `(2, -2)`, the baseline returns `-57` but records `70123`. When
event 2 is configured to throw, it propagates the supplied exception from
that unreachable event. The candidate returns `-57` and records `7013`
on both scenarios. Real faults in events 1 or 2 still escape with the same
identity when their calls are reached.

The authored Java recording model and bounded raw DEX replay agree on all
eight scenarios. The selected source has the original owner, method locator,
and prototype.
