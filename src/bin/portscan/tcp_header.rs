// const MASK_CWR: u8 = 0b1000_0000;
// const MASK_ECE: u8 = 0b0100_0000;
// const MASK_URG: u8 = 0b0010_0000;
// const MASK_ACK: u8 = 0b0001_0000;
// const MASK_PSH: u8 = 0b0000_1000;
// const MASK_RST: u8 = 0b0000_0100;
const MASK_SYN: u8 = 0b0000_0010;
// const MASK_FIN: u8 = 0b0000_0001;

pub struct TcpHeader {
    src_port: u16,
    dst_port: u16,
    ack_number: u32,
    seq_number: u32,
    data_offset: u8,
    control_flags: u8,
    window: u16,
    checksum: u16,
    urgent_ptr: u16,
}

impl TcpHeader {
    pub fn syn(src_port: u16, dst_port: u16) -> Self {
        Self {
            src_port,
            dst_port,
            ack_number: 0,
            seq_number: 0,
            data_offset: 5,
            control_flags: MASK_SYN,
            window: 0,
            checksum: 0, // TODO: handle checksum
            urgent_ptr: 0,
        }
    }
}

impl From<TcpHeader> for Vec<u8> {
    fn from(value: TcpHeader) -> Self {
        let mut header_bytes = Vec::with_capacity(80);
        header_bytes.extend_from_slice(&value.src_port.to_be_bytes());
        header_bytes.extend_from_slice(&value.dst_port.to_be_bytes());
        header_bytes.extend_from_slice(&value.seq_number.to_be_bytes());
        header_bytes.extend_from_slice(&value.ack_number.to_be_bytes());

        let offset_with_reserved = value.data_offset << 4;
        header_bytes.push(offset_with_reserved);

        header_bytes.push(value.control_flags);
        header_bytes.extend_from_slice(&value.window.to_be_bytes());
        header_bytes.extend_from_slice(&value.checksum.to_be_bytes());
        header_bytes.extend_from_slice(&value.urgent_ptr.to_be_bytes());

        header_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syn_encoding() {
        let encoded: Vec<u8> = TcpHeader::syn(23456, 80).into();
        let expected: &[u8] = &[
            0x5B, // source port
            0xA0,
            0x00, // destination port
            0x50,
            0x00, // sequence number
            0x00,
            0x00,
            0x00,
            0x00, // acknowledgment number
            0x00,
            0x00,
            0x00,
            0x50,        // data offset + reserved
            0b0000_0010, // control flags
            0x00,        // window
            0x00,
            0x00, // checksum
            0x00,
            0x00, // urgent
            0x00,
        ];
        assert_eq!(expected, encoded);
    }
}
