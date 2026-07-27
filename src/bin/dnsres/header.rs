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
    pub authoritative_answer: bool,

    /// Whether the message was truncated
    pub truncation: bool,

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
    pub fn from_bytes(bytes: &[u8]) -> Self {
        // masks for the 1st byte of flags
        const MASK_QR: u8 = 0b10000000;
        const MASK_OPCODE: u8 = 0b01111000;
        const MASK_AA: u8 = 0b00000100;
        const MASK_TC: u8 = 0b00000010;
        const MASK_RD: u8 = 0b00000001;

        // masks for the 2ndt byte of flags
        const MASK_RA: u8 = 0b10000000;
        const MASK_RCODE: u8 = 0b00001111;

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

    pub fn encode(&self) -> Vec<u8> {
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
