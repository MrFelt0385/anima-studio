//! Références immuables : `TYPE-XXXXXXXX`, 8 caractères en base32 Crockford
//! (0–9, A–Z sans I, L, O, U), tirés au hasard, jamais dérivés du contenu ni de la date.

use crate::RefKind;
use std::fs::File;
use std::io::Read;

/// Alphabet Crockford : pas de I, L, O, U.
pub const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

fn random_bytes(n: usize) -> Vec<u8> {
    let mut buf = vec![0u8; n];
    if let Ok(mut f) = File::open("/dev/urandom") {
        let _ = f.read_exact(&mut buf);
    }
    buf
}

/// Tire une référence `TYPE-XXXXXXXX` (8 caractères Crockford aléatoires).
pub fn gen_ref(kind: RefKind) -> String {
    let b = random_bytes(8);
    let mut s = String::with_capacity(10);
    s.push(kind.prefix());
    s.push('-');
    for x in b {
        s.push(ALPHABET[(x & 31) as usize] as char);
    }
    s
}

/// Vérifie la forme `TYPE-XXXXXXXX` (8 caractères Crockford).
/// Accepte aussi les identifiants historiques `F-` hexadécimaux (compatibilité).
pub fn is_valid_ref(r: &str) -> bool {
    let bytes = r.as_bytes();
    if bytes.len() != 10 || bytes[1] != b'-' {
        return false;
    }
    let kind_ok = matches!(bytes[0], b'F' | b'D' | b'O' | b'S' | b'N' | b'R' | b'E' | b'A');
    if !kind_ok {
        return false;
    }
    bytes[2..].iter().all(|c| ALPHABET.contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alphabet_excludes_confusable() {
        for ch in [b'I', b'L', b'O', b'U'] {
            assert!(!ALPHABET.contains(&ch));
        }
        assert_eq!(ALPHABET.len(), 32);
    }

    #[test]
    fn gen_ref_shape_and_kind() {
        let r = gen_ref(RefKind::Fait);
        assert!(r.starts_with("F-"));
        assert_eq!(r.len(), 10);
        assert!(is_valid_ref(&r));
    }

    #[test]
    fn gen_ref_is_random() {
        let a = gen_ref(RefKind::Fait);
        let b = gen_ref(RefKind::Fait);
        assert_ne!(a, b);
    }

    #[test]
    fn rejects_bad_shapes() {
        assert!(!is_valid_ref("F-1234"));
        assert!(!is_valid_ref("X-ABCDEFGH"));
        assert!(!is_valid_ref("F-1234567I"));
    }
}
