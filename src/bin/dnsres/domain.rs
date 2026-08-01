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
pub fn decode(bytes: &[u8], start_offset: usize) -> (String, usize) {
    let mut labels = Vec::new();

    const MASK_PTR_FLAG: u8 = 0b11000000;
    const MASK_PTR_VAL: u8 = 0b00111111;

    let mut offset = start_offset;
    while bytes[offset] != 0 {
        let is_ptr = (bytes[offset] & MASK_PTR_FLAG) == MASK_PTR_FLAG;
        if is_ptr {
            let location_bytes = [bytes[offset] & MASK_PTR_VAL, bytes[offset + 1]];
            offset = u16::from_be_bytes(location_bytes) as usize
        }

        let label_len = bytes[offset];
        let label_bytes = bytes[(offset + 1)..(offset + label_len as usize + 1)].to_vec();
        let label = String::from_utf8(label_bytes).expect("encoded domain must be utf-8");
        labels.push(label);
        offset += 1 + label_len as usize;
    }

    let domain = labels.join(".");
    let domain_starts_with_ptr = (bytes[start_offset] & MASK_PTR_FLAG) == MASK_PTR_FLAG;
    let offset_diff = if domain_starts_with_ptr {
        2
    } else {
        1 + labels.len() + labels.iter().map(|l| l.len()).sum::<usize>()
    };

    (domain, offset_diff)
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
        let (decoded, n_bytes) = decode(&encoded, 0);
        assert_eq!(decoded, expect);
        assert_eq!(n_bytes, encoded.len());
    }
}
