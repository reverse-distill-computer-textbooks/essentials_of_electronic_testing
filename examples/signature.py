"""Four-bit serial signature: polynomial x^4 + x + 1, zero seed."""
from collections import Counter
from itertools import combinations

GENERATOR = 0b10011


def signature(word: int) -> int:
    """Consume exactly eight bits, most significant first."""
    if not 0 <= word <= 255:
        raise ValueError("word must fit in eight bits")
    state = 0
    for shift in range(7, -1, -1):
        feedback = (state >> 3) ^ ((word >> shift) & 1)
        state = ((state << 1) & 15) ^ (3 if feedback else 0)
    return state


def divide(word: int) -> int:
    """Independent oracle: long divide word*x^4 by the generator."""
    dividend = word << 4
    for top in range(11, 3, -1):
        if dividend & (1 << top):
            dividend ^= GENERATOR << (top - 4)
    return dividend


def self_test() -> None:
    for word in range(256):
        assert signature(word) == divide(word), word
    for reference in range(256):
        hits = sum(signature(reference) == signature(reference ^ mask)
                   for mask in range(1, 256))
        assert hits == 15, reference
        for positions in combinations(range(8), 2):
            # Masks with two flips spanning at most four bits.
            if positions[1] - positions[0] < 4:
                mask = (1 << positions[0]) | (1 << positions[1])
                assert signature(reference) != signature(reference ^ mask)
    for mask in range(1, 256):
        # Span from lowest set bit to highest, inclusive.
        span = mask.bit_length() - (mask & -mask).bit_length() + 1
        if span <= 4:
            assert signature(mask) != 0, mask
    assert signature(0b10011) == 0
    for bad in (-1, 256):
        try:
            signature(bad)
        except ValueError:
            pass
        else:
            raise AssertionError(f"accepted out-of-range byte {bad}")


def main() -> None:
    self_test()
    counts = Counter(map(signature, range(256)))
    print(f"eight-bit inputs: 256; signatures: {len(counts)}; "
          f"inputs per signature: {min(counts.values())}..{max(counts.values())}")
    print("nonzero aliases per reference: 15/255")
    print(f"first nonzero alias of 0x00: "
          f"0x{next(w for w in range(1, 256) if signature(w) == 0):02x}")
    print("no nonzero masks of burst span <= 4 alias")


if __name__ == "__main__":
    main()
