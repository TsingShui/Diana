# Shared branch effect after reassignment review

The original `LLiveBranchEffectJoin;->route(II)I` branches into mark 4
immediately for key 1, leaving the second argument negated. Key 0 records
marks 0, 1 and 2, restores the second argument, then bypasses mark 4 and
reaches mark 5. The other keys also record mark 3 and subtract 3 from the
key. Their next branch compares only the restored second argument against -1.
Mark 5 follows both the shared effect and the bypasses. The final arithmetic
uses the updated key on the paths that executed mark 3.

The `1127a1ff` publication places `i == 1 || i != 0 && i3 >= -1` after
the conditional assignment `i -= 3`. Therefore key 3 with second argument
2 returns 2 without recording mark 4. If mark 4 was selected to throw,
the recovered route misses the original exception and records mark 5.
Key 4 with second argument -2 makes the opposite mistake. It reaches mark 4
through the new value 1 even though the original fails the threshold. A fault
at mark 3 still precedes the assignment, so later effects remain unvisited.
The direct entries and threshold boundary cases retain their observed behavior.

The executed Java model checks ordered arguments, the resulting value and
identity of the selected exception. Five baseline scenarios contradict the
independent traces. The separate raw DEX control agreed with the original
expectations.

The candidate saves the incoming key in `i4` before the entry call.
The nested comparisons that control marks 1 through 3 and the reconstructed
predicate for mark 4 all use that entry value. The path through mark 3
writes `i4 - 3` to `i`, which supplies the return calculation. With key 3
and second argument 2, the late threshold permits mark 4 and exposes its
selected exception before mark 5. With key 4 and second argument -2, the
entry key and threshold both bypass mark 4. The direct entries and inclusive
threshold still follow their original branches. All ten model scenarios
passed, including the fault before reassignment and the fault at mark 5.
