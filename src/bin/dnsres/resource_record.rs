use crate::domain;

#[derive(Debug)]
pub struct ResourceRecord {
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

impl ResourceRecord {
    /// Parses a resource record from the given bytes, which begins at the given offset, and returns
    /// the parsed record and the number of bytes read.
    ///
    /// The need for passing in the full message bytes + offset is that the domain name might use
    /// the compression format that includes pointers to earlier parts of the message (see RFC
    /// section 4.1.4)
    ///
    pub fn from_bytes(bytes: &[u8], record_offset: usize) -> (Self, usize) {
        let mut offset = record_offset;

        // assume for now that the domain name is always compressed and the offset is fully
        // contained in the 2nd byte
        let domain_location = bytes[record_offset + 1] as usize;
        let (domain, _) = domain::decode(&bytes[domain_location..]);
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

/// Represents the type of query or resource record.
///
/// In the RFC, it is a subset of the TYPE (and QTYPE) values.
///
#[derive(Debug)]
pub enum RecordType {
    A,
}

impl RecordType {
    pub fn decode(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::A),
            _ => None,
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let code: u16 = match self {
            RecordType::A => 1,
        };
        code.to_be_bytes().to_vec()
    }
}

#[derive(Debug)]
pub enum RecordClass {
    IN,
}

impl RecordClass {
    pub fn decode(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::IN),
            _ => None,
        }
    }
    pub fn encode(&self) -> Vec<u8> {
        let code: u16 = match self {
            RecordClass::IN => 1,
        };
        code.to_be_bytes().to_vec()
    }
}
