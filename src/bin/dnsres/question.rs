use crate::domain;
use crate::resource_record::{RecordClass, RecordType};

#[derive(Debug)]
pub struct Question {
    pub domain: String,
    pub query_type: RecordType,
    pub query_class: RecordClass,
}

impl Question {
    pub fn from_bytes(bytes: &[u8]) -> (Self, usize) {
        let (domain, n_domain_bytes) = domain::decode(bytes);
        let query_type = RecordType::decode(bytes[n_domain_bytes + 1])
            .expect("qtype must be decoded to a valid value");
        let query_class = RecordClass::decode(bytes[n_domain_bytes + 3])
            .expect("qclass must be decoded to a valid value");

        let question = Self {
            domain,
            query_type,
            query_class,
        };

        (question, n_domain_bytes + 4)
    }

    /// Encodes the DNS question into a vector of bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut encoded = Vec::new();
        encoded.append(&mut domain::encode(&self.domain));
        encoded.append(&mut self.query_type.encode());
        encoded.append(&mut self.query_class.encode());
        encoded
    }
}
