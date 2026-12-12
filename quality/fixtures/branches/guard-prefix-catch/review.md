# Review of `LGuardPrefixCatch;->evaluate(II)I`

The negative-key return bypasses the entire protected range. Even selecting
all faults produces no log there. For other inputs the DEX and recovered
body place the guard inside the try and before the first argument. The
second argument observes the original value for a greater guard and the
wrapped increment otherwise, including equality. The native combination
receives both returned words, so for key 1 and value 3 the pair is (5,12).

Any fault at 1, 2 or 3 leaves exactly the prefix ending at that call, then
reaches 4 with the original key. A fault at 5 reaches the same handler
after both arguments. The handler lies outside its own protection, so a
fault at 4 escapes unchanged. The baseline evaluated 2 first, changing the
prefix even when the handler returned the same integer.

This preserves the [parent](../guard-prefix/) order under both the extra
call and exception transfer. I found no unresolved paths for the stated
model. The [execution results](README.md) are separate from this reading.
