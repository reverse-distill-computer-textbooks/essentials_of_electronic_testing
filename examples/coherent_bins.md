# Coherent sampling lab

Why can the same spectral test look worse if only the timing of the test changes? An ideal two-tone signal, sampled for exactly an integer number of cycles, projects into two discrete Fourier bins when the harmonics fit below Nyquist. Detuning the generator spreads energy across bins under a rectangular window. The extra residual in this lab is **leakage**, not converter noise or newly created distortion.

[Python source](coherent_bins.py) · [Rust source](coherent_bins.rs)

```sh
python3 examples/coherent_bins.py
rustc --edition=2021 examples/coherent_bins.rs -o /tmp/coherent-bins
/tmp/coherent-bins
rustc --edition=2021 --test examples/coherent_bins.rs -o /tmp/coherent-bins-test
/tmp/coherent-bins-test
```

Both commands print:

```text
analytic bin checks: 6980
coherent residual RMS: 0.000000
detuned residual RMS: 0.234042
```

The direct DFT is intentionally quadratic so each projection is explicit. Independent analytic expectations follow from discrete orthogonality: cosine and sine with distinct integer bin indices below Nyquist sum to zero in cross-products. For these odd-length records, we double the magnitude of every positive-frequency bin to recover peak amplitude and leave DC undoubled. A sinusoid of peak amplitude A has mean-square A²/2; the software verifies this bin-energy accounting against time-domain mean-square for each coherent case.

**Try it:** In a record of 33 samples, compare a 3-cycle fundamental plus its 6-cycle harmonic to 3.25 and 6.5 cycles. Compute the residual after excluding bins 3 and 6 in both records. The exclusion is correct for the coherent case but cannot remove the off-grid tones. Before interpreting this residual as a device property, verify clock coherence or choose a window and calibrate the amplitude/noise bandwidth accordingly.
