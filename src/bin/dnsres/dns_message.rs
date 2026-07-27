use std::net::Ipv4Addr;

// masks for the 1st byte of flags
const MASK_QR: u8 = 0b10000000;
const MASK_OPCODE: u8 = 0b01111000;
const MASK_AA: u8 = 0b00000100;
const MASK_TC: u8 = 0b00000010;
const MASK_RD: u8 = 0b00000001;

// masks for the 2ndt byte of flags
const MASK_RA: u8 = 0b10000000;
const MASK_RCODE: u8 = 0b00001111;

pub struct DnsMessage {
    header: DnsHeader,
    question: DnsQuestion,
    resource_record: Option<DnsResourceRecord>,
}

impl DnsMessage {
    pub fn from_response(response: &[u8; 512]) {
        let header = DnsHeader::from_bytes(&response[..12]);
        println!("{:#?}", header);
        let mut offset = 12;

        let (question, n_question_bytes) = DnsQuestion::from_bytes(&response[offset..]);
        println!("\nParsed question:\n{:#?}", question);
        offset += n_question_bytes;

        loop {
            if response.get(offset).copied().unwrap_or_default() == 0 {
                break;
            }
            let (record, n_record_bytes) = DnsResourceRecord::from_bytes(response, offset);
            println!(
                "\nParsed {} bytes as record:\n{:#?}",
                n_record_bytes, record
            );
            offset += n_record_bytes;
        }
    }

    fn encode(&self) -> Vec<u8> {
        let mut encoded = Vec::with_capacity(96);
        encoded.append(&mut self.header.encode());
        encoded.append(&mut self.question.encode());
        encoded
    }
}

#[derive(Debug)]
struct DnsHeader {
    /// Identifier (RFC: ID)
    id: u16,

    /// Whether the message is a response or a query (RFC: QR)
    is_response: bool,

    /// Kind of query (RFC: OPCODE)
    /// Encoded into 4 bits
    opcode: u8,

    /// Whether the responding NS is authoritative (RFC: AA)
    authoritative_answer: bool,

    /// Whether the message was truncated
    truncation: bool,

    /// Whether the query should be pursued recursively (RFC: RD)
    /// The value in the query gets copied in the response.
    recursion_desired: bool,

    /// Whether the responding NS supports recursion (RFC: RA)
    recursion_available: bool,

    /// Response code (RFC: RCODE)
    /// Encoded into 4 bits
    response_code: u8,

    /// Number of questions (RFC: QDCOUNT)
    qd_count: u16,

    /// Number of answers (RFC: ANCOUNT)
    an_count: u16,

    /// Number of NS resource records (RFC: NSCOUNT)
    ns_count: u16,

    /// Number of additional resource records (RFC: ARCOUNT)
    ar_count: u16,
}

impl DnsHeader {
    fn from_bytes(bytes: &[u8]) -> Self {
        Self {
            id: u16::from_be_bytes([bytes[0], bytes[1]]),

            is_response: (bytes[2] & MASK_QR) != 0,
            opcode: (bytes[2] & MASK_OPCODE) << 3,
            authoritative_answer: (bytes[2] & MASK_AA) != 0,
            truncation: (bytes[2] & MASK_TC) != 0,
            recursion_desired: (bytes[2] & MASK_RD) != 0,

            recursion_available: (bytes[3] & MASK_RA) != 0,
            response_code: bytes[3] & MASK_RCODE,

            qd_count: u16::from_be_bytes([bytes[4], bytes[5]]),
            an_count: u16::from_be_bytes([bytes[6], bytes[7]]),
            ns_count: u16::from_be_bytes([bytes[8], bytes[9]]),
            ar_count: u16::from_be_bytes([bytes[10], bytes[11]]),
        }
    }

    fn encode(&self) -> Vec<u8> {
        let mut encoded = Vec::with_capacity(96);
        encoded.append(&mut self.id.to_be_bytes().to_vec());
        encoded.append(&mut self.encode_flags());
        encoded.append(&mut self.qd_count.to_be_bytes().to_vec());
        encoded.append(&mut self.an_count.to_be_bytes().to_vec());
        encoded.append(&mut self.ns_count.to_be_bytes().to_vec());
        encoded.append(&mut self.ar_count.to_be_bytes().to_vec());
        encoded
    }

    fn encode_flags(&self) -> Vec<u8> {
        let first_byte = (u8::from(self.is_response) << 7)
            + (self.opcode << 3)
            + (u8::from(self.authoritative_answer) << 2)
            + (u8::from(self.recursion_desired));

        vec![first_byte, self.response_code]
    }
}

#[derive(Debug)]
struct DnsQuestion {
    domain: String,
    query_type: RecordType,
    query_class: RecordClass,
}

impl DnsQuestion {
    fn from_bytes(bytes: &[u8]) -> (Self, usize) {
        let (domain, n_domain_bytes) = Self::decode_domain(bytes);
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
    fn encode(&self) -> Vec<u8> {
        let mut encoded = Vec::new();
        encoded.append(&mut Self::encode_domain(&self.domain));
        encoded.append(&mut self.query_type.encode());
        encoded.append(&mut self.query_class.encode());
        encoded
    }

    /// Encodes a domain in the format needed in the DNS message.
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

    /// Decodes a domain from the DNS question bytes, returning the decoded domain `String` and the
    /// number of bytes read.
    ///
    /// Each domain label is prepended by its length, and the whole encoded domain ends with a zero
    /// terminator.
    ///
    fn decode_domain(bytes: &[u8]) -> (String, usize) {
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
}

/// Represents the type of query or resource record.
///
/// In the RFC, it is a subset of the TYPE (and QTYPE) values.
///
#[derive(Debug)]
enum RecordType {
    A,
}

impl RecordType {
    fn decode(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::A),
            _ => None,
        }
    }

    fn encode(&self) -> Vec<u8> {
        let code: u16 = match self {
            RecordType::A => 1,
        };
        code.to_be_bytes().to_vec()
    }
}

#[derive(Debug)]
enum RecordClass {
    IN,
}

impl RecordClass {
    fn decode(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::IN),
            _ => None,
        }
    }
    fn encode(&self) -> Vec<u8> {
        let code: u16 = match self {
            RecordClass::IN => 1,
        };
        code.to_be_bytes().to_vec()
    }
}

pub fn build_query_message(domain: String) -> Vec<u8> {
    let id: u16 = rand::random();
    let id_bytes = id.to_be_bytes();
    let header = DnsHeader {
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

    let question = DnsQuestion {
        domain,
        query_type: RecordType::A,
        query_class: RecordClass::IN,
    };

    let message = DnsMessage {
        header,
        question,
        resource_record: None,
    };

    message.encode()
}

#[derive(Debug)]
struct DnsResourceRecord {
    // Domain name (RFC: NAME)
    domain: String,

    // Record type (RFC: TYPE)
    record_type: RecordType,

    // Record class (RFC: CLASS)
    record_class: RecordClass,

    // TTL (RFC: TTL)
    ttl: u32,

    // Length of record data (RFC: RDLENGTH)
    data_len: u16,

    // Record data (RFC: RDATA)
    data: Vec<u8>,
}

impl DnsResourceRecord {
    /// Parses a resource record from the given bytes, which begins at the given offset, and returns
    /// the parsed record and the number of bytes read.
    ///
    /// The need for passing in the full message bytes + offset is that the domain name might use
    /// the compression format that includes pointers to earlier parts of the message (see RFC
    /// section 4.1.4)
    ///
    fn from_bytes(bytes: &[u8], record_offset: usize) -> (Self, usize) {
        let mut offset = record_offset;

        // assume for now that the domain name is always compressed and the offset is fully
        // contained in the 2nd byte
        let domain_location = bytes[record_offset + 1] as usize;
        let (domain, _) = DnsQuestion::decode_domain(&bytes[domain_location..]);
        offset += 2;

        let record_type =
            RecordType::decode(bytes[offset + 1]).expect("bytes must decode to record type");
        offset += 2;

        let record_class = RecordClass::decode(bytes[offset + 1]).unwrap_or_else(|| {
            panic!("bytes must decode to record class {:x?}", bytes[offset + 1])
        });
        offset += 2;

        let ttl_bytes = bytes[offset..offset + 4]
            .as_array::<4>()
            .expect("must find ttl bytes");
        let ttl = u32::from_be_bytes(*ttl_bytes);
        offset += 4;

        let data_len = u16::from_be_bytes([bytes[offset], bytes[offset + 1]]);
        assert_eq!(data_len, 4);
        offset += 2;

        let data = vec![
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ];
        offset += 4;

        let record = Self {
            domain,
            record_type,
            record_class,
            ttl,
            data_len,
            data,
        };

        // we subtract the initial record offset to return the number of record bytes parsed
        (record, offset - record_offset)
    }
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
        assert_eq!(DnsQuestion::encode_domain(domain), expect)
    }

    #[test]
    fn domain_decoding() {
        let encoded = vec![
            0x03, 0x64, 0x6e, 0x73, 0x06, 0x67, 0x6f, 0x6f, 0x67, 0x6c, 0x65, 0x03, 0x63, 0x6f,
            0x6d, 0x00,
        ];
        let expect = String::from("dns.google.com");
        let (decoded, n_bytes) = DnsQuestion::decode_domain(&encoded);
        assert_eq!(decoded, expect);
        assert_eq!(n_bytes, encoded.len());
    }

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
