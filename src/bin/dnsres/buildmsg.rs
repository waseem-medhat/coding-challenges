// Example
//
// Header:
// 0016   0100     0001000000000000
// ^ ID   ^ Flags  ^ Counts
//
// Question:
// 03646e7306676f6f676c6503636f6d0000010001

// Builds a hard-coded sample DNS message for testing
pub fn build_sample_message() {
    // 16-bit ID number
    const SAMPLE_ID: u16 = 0x1616;

    // QR (1 bit):      0 for query, 1 for response
    // OPCODE (4 bits): 0 for query
    // AA (1 bit):      authoritative answer (0 in queries)
    // TC (1 bit):      truncation
    // RD (1 bit):      recursion desired (that's the ONLY one set to 1)
    // RA (1 bits):     recursion available
    // Z (3 bits):      reserved, always set to zero
    // RCODE (4 bits):  response code
    const SAMPLE_FLAGS: u16 = 0x0100;

    // counts (2 bytes each)
    // QDCOUNT: question count
    // ANCOUNT: answer count
    // NSCOUNT: NS resource count
    // ARCOUNT: additional resource count
    const SAMPLE_COUNTS: u16 = 0x0001000000000000;
}
