//! Four-bit serial signature: polynomial x^4 + x + 1, zero seed.
const GENERATOR: u16 = 0b10011;

fn signature(word: u8) -> u8 {
    let mut state = 0;
    for shift in (0..8).rev() {
        let feedback = (state >> 3) ^ ((word >> shift) & 1);
        state = ((state << 1) & 15) ^ if feedback != 0 { 3 } else { 0 };
    }
    state
}

fn divide(word: u8) -> u8 {
    let mut dividend = u16::from(word) << 4;
    for top in (4..=11).rev() {
        if dividend & (1 << top) != 0 {
            dividend ^= GENERATOR << (top - 4);
        }
    }
    dividend as u8
}

fn check() {
    for word in 0..=u8::MAX {
        assert_eq!(signature(word), divide(word), "word {word}");
    }
    for reference in 0..=u8::MAX {
        let hits = (1..=u8::MAX)
            .filter(|&mask| signature(reference) == signature(reference ^ mask))
            .count();
        assert_eq!(hits, 15, "reference {reference}");
        for low in 0..8 {
            for high in (low + 1)..8 {
                if high - low < 4 {
                    let mask = (1 << low) | (1 << high);
                    assert_ne!(signature(reference), signature(reference ^ mask));
                }
            }
        }
    }
    for mask in 1..=u8::MAX {
        let span = 8 - mask.leading_zeros() - mask.trailing_zeros();
        if span <= 4 {
            assert_ne!(signature(mask), 0, "short mask {mask}");
        }
    }
    assert_eq!(signature(0b10011), 0);
}

fn main() {
    check();
    let mut counts = [0usize; 16];
    for word in 0..=u8::MAX {
        counts[usize::from(signature(word))] += 1;
    }
    let seen = counts.iter().filter(|&&n| n != 0).count();
    let min = counts.iter().min().unwrap();
    let max = counts.iter().max().unwrap();
    let first = (1..=u8::MAX).find(|&w| signature(w) == 0).unwrap();
    println!("eight-bit inputs: 256; signatures: {seen}; inputs per signature: {min}..{max}");
    println!("nonzero aliases per reference: 15/255");
    println!("first nonzero alias of 0x00: 0x{first:02x}");
    println!("no nonzero masks of burst span <= 4 alias");
}

#[cfg(test)]
mod tests {
    #[test]
    fn exhaustive_compactor_checks() {
        super::check();
    }
}
