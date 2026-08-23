//! Representation of DNS messages
//!
//! The main message struct that matches the RFC is kept private, while exporting wrappers that
//! represent DNS queries and responses.
//!
//! Reference:
//!
//! [4.1. Messages Format](https://datatracker.ietf.org/doc/html/rfc1035#section-4.1)

use crate::header::Header;
use crate::question::Question;
use crate::resource_record::{Record, RecordClass, RecordType};

/// A wrapper for the DNS message format that represents a query
#[derive(Debug)]
pub struct Query {
    message: Message,
}

impl Query {
    pub fn new(domain: &str, query_type: RecordType) -> Self {
        let id: u16 = rand::random();
        let recursion_desired = matches!(query_type, RecordType::A);
        let header = Header {
            id,
            is_response: false,
            response_code: 0,
            is_authoritative: false,
            opcode: 0,
            is_truncated: false,
            recursion_desired,
            recursion_available: false,
            qd_count: 1,
            an_count: 0,
            ns_count: 0,
            ar_count: 0,
        };

        let question = Question {
            domain: String::from(domain),
            query_type,
            query_class: RecordClass::IN,
        };

        let message = Message {
            header,
            question,
            answer_records: vec![],
            authority_records: vec![],
            additional_records: vec![],
        };

        Self { message }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.message.to_bytes()
    }
}

/// A wrapper for the DNS message format that represents a response
#[derive(Debug)]
pub struct Response {
    message: Message,
}

impl Response {
    pub fn from_bytes(response_bytes: &[u8]) -> anyhow::Result<Self> {
        let message = Message::from_bytes(response_bytes)?;
        Ok(Self { message })
    }

    pub fn header(&self) -> &Header {
        &self.message.header
    }

    pub fn question(&self) -> &Question {
        &self.message.question
    }

    pub fn answer_records(&self) -> &[Record] {
        &self.message.answer_records
    }

    pub fn authority_records(&self) -> &[Record] {
        &self.message.authority_records
    }

    pub fn additional_records(&self) -> &[Record] {
        &self.message.additional_records
    }
}

/// A DNS message
#[derive(Debug)]
struct Message {
    header: Header,
    question: Question,
    answer_records: Vec<Record>,
    authority_records: Vec<Record>,
    additional_records: Vec<Record>,
}

impl Message {
    /// Parses the DNS header from the given bytes
    fn from_bytes(response_bytes: &[u8]) -> anyhow::Result<Self> {
        let header_bytes = &response_bytes[..12]
            .as_array()
            .expect("there must be 12 bytes for the header");
        let header = Header::from_bytes(header_bytes);
        let mut offset = 12;

        let (question, n_question_bytes) = Question::from_bytes(&response_bytes[offset..])?;
        offset += n_question_bytes;

        let answer_count = header.an_count as usize;
        let mut answer_records = Vec::with_capacity(answer_count);
        for _ in 0..answer_count {
            if response_bytes.get(offset).is_none() {
                break;
            }
            let (record, n_record_bytes) = Record::from_bytes(response_bytes, offset)?;
            answer_records.push(record);
            offset += n_record_bytes;
        }

        let authority_count = header.ns_count as usize;
        let mut authority_records = Vec::with_capacity(authority_count);
        for _ in 0..authority_count {
            if response_bytes.get(offset).is_none() {
                break;
            }
            let (record, n_record_bytes) = Record::from_bytes(response_bytes, offset)?;
            authority_records.push(record);
            offset += n_record_bytes;
        }

        let additional_count = header.ar_count as usize;
        let mut additional_records = Vec::with_capacity(additional_count);
        for _ in 0..additional_count {
            if response_bytes.get(offset).is_none() {
                break;
            }
            let (record, n_record_bytes) = Record::from_bytes(response_bytes, offset)?;
            additional_records.push(record);
            offset += n_record_bytes;
        }

        let message = Self {
            header,
            question,
            answer_records,
            authority_records,
            additional_records,
        };

        Ok(message)
    }

    fn to_bytes(&self) -> Vec<u8> {
        let mut encoded = Vec::with_capacity(96);
        encoded.append(&mut self.header.to_bytes().to_vec());
        encoded.append(&mut self.question.to_bytes());
        encoded
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn query_encoding() {
        let expect = [
            0x00, 0x16, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x64,
            0x6e, 0x73, 0x06, 0x67, 0x6f, 0x6f, 0x67, 0x6c, 0x65, 0x03, 0x63, 0x6f, 0x6d, 0x00,
            0x00, 0x01, 0x00, 0x01,
        ];
        let query = Query::new("dns.google.com", RecordType::A).to_bytes();
        assert_eq!(query[2..], expect[2..]);
    }
}
