# Review of `LGuardPrefix;->evaluate(II)I`

I compared the Smali control transfers and Java recording model with the
two ordinary method publications. This is a semantic reading of the paths.
The [fixture record](README.md) lists the executed evidence separately.

The original first invoke consumes the key and produces the comparison
word. A strict greater-than skips the increment. Equality and the less-than
case both add three with integer wrapping. The recovered local holds the
first invoke result. The return then calls site 2 with the key and site 3
with the conditional value. The comparison in that second argument reads
the saved local and has no remaining effect.

On the baseline, evaluating site 2 before the condition made the normal
`keep` trace begin with 2. The sums could still agree. On the candidate a
fault at 1 prevents both addends, a fault at 2 prevents site 3, and a fault
at 3 preserves the preceding two calls. Selecting both 1 and 2 therefore
escapes at 1. All three propagate the original exception object.

The temporary is necessary to preserve evaluation order. I found no
unresolved path under this helper model.
