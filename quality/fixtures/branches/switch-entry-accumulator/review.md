# Switch entry accumulator review

The review compares the original `choose(I)I` Smali paths with the ordinary
candidate publication, including the recording helper. The initialized source
temporary holds 4 before dispatch. Case 10 records event 1 and sets the
temporary to 7 only after that call returns. It jumps across the physical
case 40 block to the shared case 11 entry, rendered as a lexical fallthrough.
Case 11
records event 2 and adds 6 to the current temporary, so direct entry produces
10 and fallthrough produces 13. Neither path resets the incoming value at the
shared entry.

Case 40 and the default each make one recording call and produce 16 and -1
respectively. They do not read the accumulated temporary. If event 1 throws,
the shared call remains unvisited. If event 2 throws, the trace still includes
the effects of the prefix that reached it. The original supplied exception
propagates in both cases.

For the packed-switch discovery case, the restored case 10 sets the entry
temporary to 1 over the direct-entry value 0. Both paths then share the
addition of 2 and reach the common return. Keys 12 and default keep their
separate values, 3 and -1.

The seven executed recording-model scenarios and the structure check agreed
with this review. The outcomes are scoped to the modeled paths and the
submitted DEX. The model does not execute Android services.
