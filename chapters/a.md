# Appendix A — Binary polynomials in signature analysis

Over GF(2), equal powers cancel and coefficient addition is XOR. The representation makes compactors analyzable as linear maps. See the [serial signature lab](../examples/signature.md) ([reader lab entry](../start.md#response-compaction-lab)) for an executable example.

## A.1 Multiplying binary polynomials

Shift each contributing copy of the multiplicand by the corresponding exponent and combine by XOR. This is carryless multiplication; replacing it with integer multiplication gives incorrect coefficients when degrees overlap.

## A.2 Finding the remainder

Align the leading term of the divisor with the highest remaining term and XOR to cancel it. Stop only when the remainder degree is smaller. Use the remainder as a signature after specifying bit order, initial state and any appended zeros.

## Worked example

Multiplying x+1 by x+1 yields x²+1 because the two x terms cancel. Dividing x³+1 by x²+x+1 leaves zero because the product of the divisor and x+1 is x³+1.

## Check your understanding

**Does remainder zero mean the input polynomial was zero?** No; it could be a nonzero multiple of the divisor. **What hardware operation implements the subtraction?** XOR, since addition and subtraction coincide in GF(2).
