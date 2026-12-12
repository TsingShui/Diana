# Review of `LWordLifetimes;`

All six members take two integers and return an integer. I read the
assembled branches and the candidate output against the helper model.
The [fixture record](README.md) includes the baseline discrepancies and
the separately executed scenarios.

- **entries** keeps the incoming x in the last addend. Case 0 updates the
  first term only after 8 returns. Case 1 updates only y. The other keys
  subtract y from x. The baseline used the updated x twice on case 0.
- **carried** saves the difference using this iteration's x before 5 and
  6 update it. Both new values reach the next iteration. Starting at zero
  gives x values 0, 21, 231 and 2331, and final y is minus 252. The result
  is 2583. Subtracting the next x one iteration too early changes the result
  even when the helper events agree.
- **swap** saves incoming y before installing the sum with site 5. The
  nested arm evaluates 7 before 8 and keeps y. In the default only the
  second word is complemented. The final 3 and 4 arguments stay distinct
  when the first arm changes y.
- **words** uses two occurrences of a single XOR with different operands.
  One path has the original XOR word twice, the other has integer one
  twice. Both cancel. The input to the remaining subtraction is zero
  below three and x otherwise. Neither occurrence needs Boolean operands.
- **implied** reaches the inner comparison only after x equals the saved
  y and 8 returns a nonpositive result. The inequality can never hold.
  The candidate retains the short-circuit call to 8 and removes the
  impossible read. On the other keys site 7 updates y or 13 updates x.
  Only a smaller updated y requires 2 and 3 instead of 4.
- **oneTest** computes the two effectful operands once. The register
  pair entering the shared invoke is (9,3) on equality and (10,0)
  otherwise. For x equal to minus 1431655766 the two sides agree modulo
  2^32. The chosen call precedes 11 and 4. The baseline duplicated 7 and
  8 even when the final result was unchanged.

An uncaught helper fault ends evaluation at the logged site, including in
nested operands. Results with arithmetic overflow are interpreted as signed
32-bit words. No additional unreviewed helper behavior is assumed.
