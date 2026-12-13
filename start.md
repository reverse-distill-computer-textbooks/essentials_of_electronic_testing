# Start here

A passing functional test is evidence about what you measured, not proof that a chip has no defects. The guide separates three questions that often get mixed together: **what can go wrong**, **what can the test observe**, and **what is an acceptable decision under cost and time constraints**?

![From defect to test decision](images/test-evidence.svg)

1. Start with [economics](chapters/03.md) and [fault models](chapters/04.md). Keep real defects, modeled faults, observable errors, and customer escapes distinct.
2. Use [memory tests](chapters/09.md) and [analog measurement](chapters/10.md) to see why changing the signal type changes the observation model.
3. Finish with [on-chip tests](chapters/15.md) and [system integration](chapters/18.md). Design for observability before you need it.

## Response compaction lab

Two different response streams can map to the same signature. Quantify aliasing for an eight-bit input and a four-bit serial register. The [lab notes](examples/signature.md) explain the uniform-mask result and short-burst limit and give commands for Python, Rust, and SystemVerilog.

[Python source](examples/signature.py) · [Rust source](examples/signature.rs) · [RTL source](examples/signature.sv) · [RTL testbench](examples/signature_tb.sv)

**Check your intuition:** Decreasing the percentage of undetected masks does not tell you by itself which physical defects escape. That needs a model of how faults produce response differences, including how often they are exercised and observed.

## Coherent sampling lab

Measure how an off-grid tone leaks into neighboring bins even without quantization or noise. The [lab notes](examples/coherent_bins.md) distinguish the finite-record measurement from a converter defect.

[Python source](examples/coherent_bins.py) · [Rust source](examples/coherent_bins.rs)

## Reading the book alongside the notes

The navigation follows the nineteen chapters and three appendices of the first Kluwer edition. Each section number is a cross-reference to the book; the guides use original headings and examples. For more worked problems, look for the question and answer blocks near the end of each chapter.
