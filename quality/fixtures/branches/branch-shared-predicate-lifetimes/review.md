# Shared predicate and Phi review

The original code dispatches directly when the first argument is 1. An
original value of 0 records events 0 and 1 and goes to event 4. Every other
value reaches event 2, then subtracts three before comparing the second
argument against `-1`. The shared entry sees that updated value on the
long route and the original first argument on direct dispatch.

The candidate preserves the original argument in a separate source local
while the working argument holds the value selected by the incoming path.
The shared event is reached for an original value of 1 or for a long route
whose second argument is at least `-1`. The subtraction cannot change which
original entry tests were taken. Each completed route returns the working
value multiplied by 11 plus the second argument.

For `(3, 2)`, the updated value is 0 and event 3 remains reachable. For
`(4, -2)`, the updated value is 1 and event 3 stays unreachable. The
baseline got both event decisions wrong even though the normal return
values happened to agree. Fault injection at the shared event directly
observes the same divergence.

The candidate agrees with the authored expectations for all nine behavior
scenarios. The bounded raw DEX replay separately confirms the results,
recorded order, and identity of each supplied fault on the original paths.
