# Semantic review of JVM local resets

In `ProtectedReset.run`, the protected call at byte 4 must finish before
the write at byte 7 changes the local. A fault there leaves the initial
zero. Later faults reach the same handler with value one. The baseline
source records that value in the handler but skips the store at byte 39,
so the subsequent observer receives one and the method returns one. The
repaired source restores zero before the post-try read and return. Normal
completion retains one and both out-of-range exception paths escape.

`SiblingReset.run` adds a separate handler for `IllegalArgumentException`.
Its computed new value uses either the successful protected write or the
initial zero when the write fails. The two handlers each use the state at
their own entry. After an `IllegalStateException` from event 2, the first
handler records five and must replace it with zero before the shared
observation. The baseline leaves five in the local. The candidate restores
the zero assignment without moving the sibling calculation or the shared
consumption. An exception thrown by either handler escapes with its own type
and message and ends the trace at the throwing event.

The repair keeps incoming literal facts only for locals untouched by the
protected body. The first handler can receive the changed local, regardless
of which statement throws. Recompilation and execution confirm the expected
returns, escaping exceptions, call arguments and event order for all 13
authored scenarios on the candidate. The raw exception table and stores
establish the protected ranges and local writes independently of source
recovery. The fixture observes no exceptional paths from helper internals
beyond the configured events.
