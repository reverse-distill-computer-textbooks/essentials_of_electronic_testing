# Appendix B — Picking polynomials for long register cycles

A primitive degree-n binary polynomial has a root of multiplicative order 2ⁿ−1. A corresponding correctly wired recurrence can enumerate every nonzero n-bit state before repeating; the all-zero state is still absorbing in the homogeneous XOR-feedback recurrence.

## Why primitive and irreducible differ

Irreducible means no nontrivial polynomial factor over GF(2). Primitive also constrains the period. Not every irreducible polynomial generates all nonzero states.

## When to use the lookup

Use a vetted polynomial to select a long period, then test coefficient ordering, shift direction, output convention and initialization. A primitive recurrence does not by itself guarantee good fault coverage or a cryptographically unpredictable sequence.

## Worked example

For degree two, consider the state map (a,b) → (b,a XOR b). Starting from 10 it visits 01, 11, and 10, the full three-state nonzero cycle. Starting from 00 it stays at 00.

## Check your understanding

**Is nonzero seeding enough for the longest possible cycle in any recurrence?** No; the recurrence must also have the appropriate order. **Why test the implementation after looking up taps?** Common conventions summarize the same abstract polynomial with different wiring directions.
