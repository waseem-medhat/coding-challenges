//! Utilities for domain names.
//!
//! The encoded form of a domain name consists of each domain label prepended by its length, and the
//! whole encoded domain ends with a zero byte as a terminator making the total length equal to:
//! domain length + number of labels + 1.
//!
//! Reference:
//!
//! [3.1. Name space definitions](https://datatracker.ietf.org/doc/html/rfc1035#section-3.1)

/// Encodes a domain in the format needed in the DNS message.
pub fn encode(domain: &str) -> Vec<u8> {
    let num_labels = domain
        .as_bytes()
        .iter()
        .filter(|byte| **byte == b'.')
        .count();

    let mut encoded = Vec::with_capacity(domain.len() + num_labels + 1);
    for label in domain.split('.') {
        encoded.push(label.len() as u8);
        encoded.append(&mut label.as_bytes().to_vec());
    }
    encoded.push(0);
    encoded
}

/// Decodes a domain from the DNS question bytes, returning the decoded domain `String` and the
/// number of bytes read.
pub fn decode(bytes: &[u8]) -> (String, usize) {
    let mut domain = String::new();
    let mut cursor = 0;
    while bytes[cursor] != 0 {
        let label_len = bytes[cursor];
        let label_bytes = bytes[(cursor + 1)..(cursor + label_len as usize + 1)].to_vec();
        let label = String::from_utf8(label_bytes).expect("encoded domain must be utf-8");
        if domain.is_empty() {
            domain.push_str(&label);
        } else {
            domain.push('.');
            domain.push_str(&label);
        }
        cursor += 1 + label_len as usize;
    }
    (domain, cursor + 1)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn domain_encoding() {
        let domain = "dns.google.com";
        let expect = vec![
            0x03, 0x64, 0x6e, 0x73, 0x06, 0x67, 0x6f, 0x6f, 0x67, 0x6c, 0x65, 0x03, 0x63, 0x6f,
            0x6d, 0x00,
        ];
        assert_eq!(encode(domain), expect)
    }

    #[test]
    fn domain_decoding() {
        let encoded = vec![
            0x03, 0x64, 0x6e, 0x73, 0x06, 0x67, 0x6f, 0x6f, 0x67, 0x6c, 0x65, 0x03, 0x63, 0x6f,
            0x6d, 0x00,
        ];
        let expect = String::from("dns.google.com");
        let (decoded, n_bytes) = decode(&encoded);
        assert_eq!(decoded, expect);
        assert_eq!(n_bytes, encoded.len());
    }
}
