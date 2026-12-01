# Shared switch entry review

`route(II)I` updates `trace` before selecting a case. The original and
recovered programs each execute that update once for every invocation. Keys
`0` and `2` then take the shared `value + 7` return. Key `1` performs the same
arithmetic through its own original entry. The default returns `42` after the
same trace update. The candidate preserves the distinct entry for key `1` and
groups only the two keys that share an original destination. The arithmetic
uses ordinary Java `int` operations on every route.

The baseline returns the same values on these paths and duplicates the shared
entry in the displayed switch. The DecBench structure check fails on that
baseline and passes on the candidate. Compiling the candidate's recovered class
and running `CheckSwitchEntry` separately confirms the expected results and
final trace for the four authored calls.
