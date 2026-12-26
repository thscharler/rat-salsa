#![allow(dead_code)]

pub(crate) fn ctrl(c: char) -> Option<char> {
    match c {
        'a' | 'A' => Some(A),
        'b' | 'B' => Some(B),
        'c' | 'C' => Some(C),
        'd' | 'D' => Some(D),
        'e' | 'E' => Some(E),
        'f' | 'F' => Some(F),
        'g' | 'G' => Some(G),
        'h' | 'H' => Some(H),
        'i' | 'I' => Some(I),
        'j' | 'J' => Some(J),
        'k' | 'K' => Some(K),
        'l' | 'L' => Some(L),
        'm' | 'M' => Some(M),
        'n' | 'N' => Some(N),
        'o' | 'O' => Some(O),
        'p' | 'P' => Some(P),
        'q' | 'Q' => Some(Q),
        'r' | 'R' => Some(R),
        's' | 'S' => Some(S),
        't' | 'T' => Some(T),
        'u' | 'U' => Some(U),
        'v' | 'V' => Some(V),
        'w' | 'W' => Some(W),
        'x' | 'X' => Some(X),
        'y' | 'Y' => Some(Y),
        'z' | 'Z' => Some(Z),
        _ => None,
    }
}

pub(crate) const A: char = '\x01';
pub(crate) const B: char = '\x02';
pub(crate) const C: char = '\x03';
pub(crate) const D: char = '\x04';
pub(crate) const E: char = '\x05';
pub(crate) const F: char = '\x06';
pub(crate) const G: char = '\x07';
pub(crate) const H: char = '\x08';
pub(crate) const BS: char = '\x08';
pub(crate) const I: char = '\x09';
pub(crate) const J: char = '\x0A';
pub(crate) const K: char = '\x0B';
pub(crate) const L: char = '\x0C';
pub(crate) const M: char = '\x0D';
pub(crate) const N: char = '\x0E';
pub(crate) const O: char = '\x0F';
pub(crate) const P: char = '\x10';
pub(crate) const Q: char = '\x11';
pub(crate) const R: char = '\x12';
pub(crate) const S: char = '\x13';
pub(crate) const T: char = '\x14';
pub(crate) const U: char = '\x15';
pub(crate) const V: char = '\x16';
pub(crate) const W: char = '\x17';
pub(crate) const X: char = '\x18';
pub(crate) const Y: char = '\x19';
pub(crate) const Z: char = '\x1A';
pub(crate) const DEL: char = '\x7F';
