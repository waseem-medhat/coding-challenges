//! Representation of a DNS header

/// A DNS message header
///
/// Reference:
///
/// [4.1.1. Header section format](https://datatracker.ietf.org/doc/html/rfc1035#section-4.1.1)
#[derive(Debug)]
pub struct Header {
    /// Identifier (RFC: ID)
    pub id: u16,

    /// Whether the message is a response or a query (RFC: QR)
    pub is_response: bool,

    /// Kind of query (RFC: OPCODE)
    /// Encoded into 4 bits
    pub opcode: u8,

    /// Whether the responding NS is authoritative (RFC: AA)
    pub is_authoritative: bool,

    /// Whether the message was truncated
    pub is_truncated: bool,

    /// Whether the query should be pursued recursively (RFC: RD)
    /// The value in the query gets copied in the response.
    pub recursion_desired: bool,

    /// Whether the responding NS supports recursion (RFC: RA)
    pub recursion_available: bool,

    /// Response code (RFC: RCODE)
    /// Encoded into 4 bits
    pub response_code: u8,

    /// Number of questions (RFC: QDCOUNT)
    pub qd_count: u16,

    /// Number of answers (RFC: ANCOUNT)
    pub an_count: u16,

    /// Number of NS resource records (RFC: NSCOUNT)
    pub ns_count: u16,

    /// Number of additional resource records (RFC: ARCOUNT)
    pub ar_count: u16,
}

impl Header {
    /// Parses the DNS header from the given 12-byte array
    pub fn from_bytes(header_bytes: &[u8; 12]) -> Self {
        // masks for the 1st byte of flags
        const MASK_QR: u8 = 0b10000000;
        const MASK_OPCODE: u8 = 0b01111000;
        const MASK_AA: u8 = 0b00000100;
        const MASK_TC: u8 = 0b00000010;
        const MASK_RD: u8 = 0b00000001;

        // masks for the 2nd byte of flags
        const MASK_RA: u8 = 0b10000000;
        const MASK_RCODE: u8 = 0b00001111;

        Self {
            id: u16::from_be_bytes([header_bytes[0], header_bytes[1]]),

            is_response: (header_bytes[2] & MASK_QR) != 0,
            opcode: (header_bytes[2] & MASK_OPCODE) << 3,
            is_authoritative: (header_bytes[2] & MASK_AA) != 0,
            is_truncated: (header_bytes[2] & MASK_TC) != 0,
            recursion_desired: (header_bytes[2] & MASK_RD) != 0,

            recursion_available: (header_bytes[3] & MASK_RA) != 0,
            response_code: header_bytes[3] & MASK_RCODE,

            qd_count: u16::from_be_bytes([header_bytes[4], header_bytes[5]]),
            an_count: u16::from_be_bytes([header_bytes[6], header_bytes[7]]),
            ns_count: u16::from_be_bytes([header_bytes[8], header_bytes[9]]),
            ar_count: u16::from_be_bytes([header_bytes[10], header_bytes[11]]),
        }
    }

    /// Encodes the header into bytes
    /// TODO: try returning a 12-byte array instead of Vec
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut encoded = Vec::with_capacity(12);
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
            + (u8::from(self.is_authoritative) << 2)
            + (u8::from(self.recursion_desired));

        vec![first_byte, self.response_code]
    }
}
