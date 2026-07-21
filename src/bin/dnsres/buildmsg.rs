// Builds a hard-coded sample DNS message for testing
pub fn build_sample_message() -> Vec<u8> {
    let header = build_header();
    let question = build_question("dns.google.com");

    header.iter().chain(question.iter()).copied().collect()
}

/// Builds the DNS query header. The values are hard-coded for now to fit the initial functionality.
fn build_header() -> [u8; 12] {
    [
        0x00, 0x16, // ID (TODO: add generation)
        0x01, 0x00, // Flags
        0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Counts
    ]
}

fn build_question(domain: &str) -> Vec<u8> {
    let mut encoded_domain = encode_domain(domain);
    let mut question = Vec::with_capacity(encoded_domain.len() + 4);
    question.append(&mut encoded_domain);
    question.append(&mut vec![0x00, 0x01, 0x00, 0x01]);
    question
}

/// Encodes a domain in the format needed in the DNS message
///
/// Each domain label is prepended by its length, and the whole encoded domain ends with a zero
/// terminator, making the total length equal to: domain length + number of labels + 1.
///
fn encode_domain(domain: &str) -> Vec<u8> {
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
        assert_eq!(encode_domain(domain), expect)
    }

    #[test]
    fn test_message() {
        let expect = [
            0x00, 0x16, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x64,
            0x6e, 0x73, 0x06, 0x67, 0x6f, 0x6f, 0x67, 0x6c, 0x65, 0x03, 0x63, 0x6f, 0x6d, 0x00,
            0x00, 0x01, 0x00, 0x01,
        ];
        assert_eq!(build_sample_message(), expect)
    }
}
