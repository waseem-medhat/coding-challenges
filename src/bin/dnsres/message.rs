use crate::header::Header;
use crate::question::Question;
use crate::resource_record::{RecordClass, RecordType, ResourceRecord};

// A wrapper for the DNS message format that represents a query
#[derive(Debug)]
pub struct Query {
    message: Message,
}

impl Query {
    pub fn new(domain: &str) -> Self {
        let id: u16 = rand::random();
        let header = Header {
            id,
            is_response: false,
            response_code: 0,
            is_authoritative: false,
            opcode: 0,
            is_truncated: false,
            recursion_desired: true,
            recursion_available: false,
            qd_count: 1,
            an_count: 0,
            ns_count: 0,
            ar_count: 0,
        };

        let question = Question {
            domain: String::from(domain),
            query_type: RecordType::A,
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

// A wrapper for the DNS message format that represents a response
#[derive(Debug)]
pub struct Response {
    message: Message,
}

impl Response {
    pub fn from_bytes(response_bytes: &[u8; 512]) -> Self {
        Self {
            message: Message::from_bytes(response_bytes),
        }
    }

    pub fn header(&self) -> &Header {
        &self.message.header
    }

    pub fn question(&self) -> &Question {
        &self.message.question
    }

    pub fn resource_records(&self) -> &[ResourceRecord] {
        &self.message.answer_records
    }
}

// A DNS message
#[derive(Debug)]
struct Message {
    header: Header,
    question: Question,
    answer_records: Vec<ResourceRecord>,
    authority_records: Vec<ResourceRecord>,
    additional_records: Vec<ResourceRecord>,
}

impl Message {
    /// Parses the DNS header from the given 512-byte array
    fn from_bytes(response_bytes: &[u8; 512]) -> Self {
        let header_bytes = &response_bytes[..12]
            .as_array()
            .expect("there must be 12 bytes for the header");
        let header = Header::from_bytes(header_bytes);
        let mut offset = 12;

        let (question, n_question_bytes) = Question::from_bytes(&response_bytes[offset..]);
        offset += n_question_bytes;

        let an_count = header.an_count as usize;
        let mut answer_records = Vec::with_capacity(an_count);
        for _ in 0..an_count {
            if response_bytes.get(offset).copied().unwrap_or_default() == 0 {
                break;
            }
            let (record, n_record_bytes) = ResourceRecord::from_bytes(response_bytes, offset);
            answer_records.push(record);
            offset += n_record_bytes;
        }

        let ns_count = header.ns_count as usize;
        let mut authority_records = Vec::with_capacity(ns_count);
        for _ in 0..ns_count {
            if response_bytes.get(offset).copied().unwrap_or_default() == 0 {
                break;
            }
            let (record, n_record_bytes) = ResourceRecord::from_bytes(response_bytes, offset);
            authority_records.push(record);
            offset += n_record_bytes;
        }

        let ar_count = header.ar_count as usize;
        let mut additional_records = Vec::with_capacity(ar_count);
        for _ in 0..ar_count {
            if response_bytes.get(offset).copied().unwrap_or_default() == 0 {
                break;
            }
            let (record, n_record_bytes) = ResourceRecord::from_bytes(response_bytes, offset);
            additional_records.push(record);
            offset += n_record_bytes;
        }

        Self {
            header,
            question,
            answer_records,
            authority_records,
            additional_records,
        }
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
        let query = Query::new("dns.google.com").to_bytes();
        assert_eq!(query[2..], expect[2..])
    }
}
