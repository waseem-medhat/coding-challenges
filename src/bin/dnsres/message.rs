use crate::header::Header;
use crate::question::Question;
use crate::resource_record::{RecordClass, RecordType, ResourceRecord};

// TODO: make private and use something like DnsQuery/DnsResponse
#[derive(Debug)]
pub struct Message {
    pub header: Header,
    pub question: Question,
    pub resource_records: Vec<ResourceRecord>,
}

impl Message {
    pub fn from_response(response: &[u8; 512]) -> Self {
        let header = Header::from_bytes(&response[..12]);
        let mut offset = 12;

        let (question, n_question_bytes) = Question::from_bytes(&response[offset..]);
        offset += n_question_bytes;

        let mut resource_records = vec![];
        loop {
            if response.get(offset).copied().unwrap_or_default() == 0 {
                break;
            }
            let (record, n_record_bytes) = ResourceRecord::from_bytes(response, offset);
            resource_records.push(record);
            offset += n_record_bytes;
        }

        Self {
            header,
            question,
            resource_records,
        }
    }

    fn encode(&self) -> Vec<u8> {
        let mut encoded = Vec::with_capacity(96);
        encoded.append(&mut self.header.encode());
        encoded.append(&mut self.question.encode());
        encoded
    }
}

pub fn build_query_message(domain: String) -> Vec<u8> {
    let id: u16 = rand::random();
    let header = Header {
        id,
        is_response: false,
        response_code: 0,
        authoritative_answer: false,
        opcode: 0,
        truncation: false,
        recursion_desired: true,
        recursion_available: false,
        qd_count: 1,
        an_count: 0,
        ns_count: 0,
        ar_count: 0,
    };

    let question = Question {
        domain,
        query_type: RecordType::A,
        query_class: RecordClass::IN,
    };

    let message = Message {
        header,
        question,
        resource_records: vec![],
    };

    message.encode()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_message() {
        let expect = [
            0x00, 0x16, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x64,
            0x6e, 0x73, 0x06, 0x67, 0x6f, 0x6f, 0x67, 0x6c, 0x65, 0x03, 0x63, 0x6f, 0x6d, 0x00,
            0x00, 0x01, 0x00, 0x01,
        ];
        assert_eq!(
            build_query_message(String::from("dns.google.com"))[2..],
            expect[2..]
        )
    }
}
