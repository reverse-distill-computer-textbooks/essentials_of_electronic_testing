# Response compaction and exact aliasing

A tester can compare all captured bits against a golden trace or compress them into a smaller signature. The signature saves bandwidth, but different traces can produce the same signature. This lab models an eight-bit, fixed-length response stream and a four-bit **serial** LFSR compactor. It is not a multi-input signature register, nor a model of any physical circuit's defect distribution.

[Python implementation](signature.py) · [Rust implementation](signature.rs) · [SystemVerilog implementation](signature.sv) · [RTL testbench](signature_tb.sv)

From the repository root:

```sh
python3 examples/signature.py
rustc --edition=2021 examples/signature.rs -o /tmp/signature-rs
/tmp/signature-rs
rustc --edition=2021 --test examples/signature.rs -o /tmp/signature-rs-test
/tmp/signature-rs-test
iverilog -g2012 -s signature_tb -o /tmp/signature-vvp examples/signature.sv examples/signature_tb.sv
vvp /tmp/signature-vvp
```

The Python and Rust programs print:

```text
eight-bit inputs: 256; signatures: 16; inputs per signature: 16..16
nonzero aliases per reference: 15/255
first nonzero alias of 0x00: 0x13
no nonzero masks of burst span <= 4 alias
```

## Why the alias count is exact

Treat a byte as a polynomial with the most significant bit as the coefficient of degree seven. The signature is the remainder of the byte polynomial multiplied by x⁴, divided by g(x) = x⁴ + x + 1 over GF(2). Multiplication by x⁴ is invertible modulo g because g has constant term one. The signature map therefore has rank four: every one of the 16 remainders has exactly 16 preimages. The map is linear, so each good reference has 15 other traces with its signature. The programs check all 256 remainders against polynomial long division and all 65,280 nonzero reference/mask pairs.

A uniform draw from **all nonzero** masks gives an alias probability of 15/255 = 1/17, not 1/16. If zero is included uniformly, signature equality has probability 16/256 = 1/16, but one of those cases is no error. Real defect-induced masks need not be uniformly distributed. For a fixed error mask, detection is deterministic: the mask either lies in the kernel or it does not.

## Why short bursts differ

Burst span is the distance between the first and last changed positions, inclusive. A nonzero burst of span four or less is xᵏ times a nonzero polynomial of degree at most three. The degree-four g cannot divide the short polynomial and is coprime to x, so the burst cannot alias. Mask 0x13 has span five and equals g itself, giving an explicit counterexample just outside that guarantee. The RTL checks all bytes against a separate long-division testbench and tests hold on a stalled cycle after each valid bit.

**Try it:** Compare the compactor with a four-bit truncation that keeps only the low nibble. Both use four result bits and have the same number of colliding nonzero masks under a uniform distribution, but truncation misses a one-bit change in the discarded half. Choose a compactor based on the response patterns you expect, not just register width.
