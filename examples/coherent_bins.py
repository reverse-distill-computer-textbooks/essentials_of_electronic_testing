"""Rectangular-window projection, with no device or converter model."""
from math import cos, hypot, isclose, pi, sin, sqrt


def amplitudes(samples):
    n = len(samples)
    if n < 3 or n % 2 == 0:
        raise ValueError("use an odd record length >= 3; no Nyquist bin")
    bins = []
    for k in range(n // 2 + 1):
        phase = [2 * pi * k * t / n for t in range(n)]
        x = sum(v * cos(p) for v, p in zip(samples, phase))
        y = sum(v * sin(p) for v, p in zip(samples, phase))
        bins.append(hypot(x, y) * (1 if k == 0 else 2) / n)
    return bins


def wave(n, k):
    return [0.25 + 0.8 * cos(2 * pi * k * t / n + 0.21)
            + 0.04 * sin(4 * pi * k * t / n) for t in range(n)]


def check():
    count = 0
    for n in range(9, 70, 2):
        for k in range(1, (n - 1) // 4 + 1):
            samples = wave(n, k)
            bins = amplitudes(samples)
            for j, a in enumerate(bins):
                expected = {0: 0.25, k: 0.8, 2*k: 0.04}.get(j, 0)
                assert isclose(a, expected, abs_tol=1e-12)
                count += 1
            time = sum(x*x for x in samples) / n
            frequency = bins[0]**2 + sum(a*a/2 for a in bins[1:])
            assert isclose(time, frequency, abs_tol=1e-12)
    return count


def residual(bins, keep):
    return sqrt(sum(a*a/2 for k, a in enumerate(bins) if k and k not in keep))


if __name__ == "__main__":
    print(f"analytic bin checks: {check()}")
    print(f"coherent residual RMS: {residual(amplitudes(wave(33, 3)), {3, 6}):.6f}")
    print(f"detuned residual RMS: {residual(amplitudes(wave(33, 3.25)), {3, 6}):.6f}")
