#![allow(dead_code)]

pub fn ctrl(c: char) -> Option<char> {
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

pub const A: char = '\x01';
pub const B: char = '\x02';
pub const C: char = '\x03';
pub const D: char = '\x04';
pub const E: char = '\x05';
pub const F: char = '\x06';
pub const G: char = '\x07';
pub const H: char = '\x08';
pub const BS: char = '\x08';
pub const I: char = '\x09';
pub const J: char = '\x0A';
pub const K: char = '\x0B';
pub const L: char = '\x0C';
pub const M: char = '\x0D';
pub const N: char = '\x0E';
pub const O: char = '\x0F';
pub const P: char = '\x10';
pub const Q: char = '\x11';
pub const R: char = '\x12';
pub const S: char = '\x13';
pub const T: char = '\x14';
pub const U: char = '\x15';
pub const V: char = '\x16';
pub const W: char = '\x17';
pub const X: char = '\x18';
pub const Y: char = '\x19';
pub const Z: char = '\x1A';
pub const DEL: char = '\x7F';
