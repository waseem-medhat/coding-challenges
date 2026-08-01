use crate::domain;
use crate::resource_record::{RecordClass, RecordType};

/// A DNS message question
///
/// Reference:
///
/// [4.1.2. Question section format](https://datatracker.ietf.org/doc/html/rfc1035#section-4.1.2)
#[derive(Debug)]
pub struct Question {
    pub domain: String,
    pub query_type: RecordType,
    pub query_class: RecordClass,
}

impl Question {
    /// Parses the DNS question from the given byte slice
    pub fn from_bytes(bytes: &[u8]) -> (Self, usize) {
        let (domain, n_domain_bytes) = domain::decode(bytes, 0);
        let query_type = RecordType::from_byte(bytes[n_domain_bytes + 1])
            .expect("qtype must be decoded to a valid value");
        let query_class = RecordClass::from_byte(bytes[n_domain_bytes + 3])
            .expect("qclass must be decoded to a valid value");

        let question = Self {
            domain,
            query_type,
            query_class,
        };

        (question, n_domain_bytes + 4)
    }

    /// Encodes the DNS question into a vector of bytes
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut encoded = Vec::new();
        encoded.append(&mut domain::encode(&self.domain));
        encoded.append(&mut self.query_type.to_bytes().to_vec());
        encoded.append(&mut self.query_class.to_bytes().to_vec());
        encoded
    }
}
