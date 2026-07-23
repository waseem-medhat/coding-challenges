pub struct DnsMessage {
    header: DnsHeader,
    question: DnsQuestion,
}

impl DnsMessage {
    fn encode(&self) -> Vec<u8> {
        let mut encoded = Vec::with_capacity(96);
        encoded.append(&mut self.header.encode());
        encoded.append(&mut self.question.encode());
        encoded
    }
}

struct DnsHeader {
    id: u16,
    flags: u16,
    qd_count: u16,
    an_count: u16,
    ns_count: u16,
    ar_count: u16,
}

impl DnsHeader {
    fn encode(&self) -> Vec<u8> {
        let mut encoded = Vec::with_capacity(96);
        encoded.append(&mut self.id.to_be_bytes().to_vec());
        encoded.append(&mut self.flags.to_be_bytes().to_vec());
        encoded.append(&mut self.qd_count.to_be_bytes().to_vec());
        encoded.append(&mut self.an_count.to_be_bytes().to_vec());
        encoded.append(&mut self.ns_count.to_be_bytes().to_vec());
        encoded.append(&mut self.ar_count.to_be_bytes().to_vec());
        encoded
    }
}

struct DnsQuestion {
    domain: String,
    query_type: QueryType,
    query_class: QueryClass,
}

impl DnsQuestion {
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
}

enum QueryType {
    A,
}

impl QueryType {
    fn encode(&self) -> Vec<u8> {
        let code: u16 = match self {
            QueryType::A => 1,
        };
        code.to_be_bytes().to_vec()
    }
}

enum QueryClass {
    IN,
}

impl QueryClass {
    fn encode(&self) -> Vec<u8> {
        let code: u16 = match self {
            QueryClass::IN => 1,
        };
        code.to_be_bytes().to_vec()
    }
}

pub fn build_query_message(domain: String) -> Vec<u8> {
    let id: u16 = rand::random();
    let id_bytes = id.to_be_bytes();
    println!("using id {:02x}{:02x}", id_bytes[0], id_bytes[1]);
    let header = DnsHeader {
        id,
        flags: 0x0100,
        qd_count: 1,
        an_count: 0,
        ns_count: 0,
        ar_count: 0,
    };

    let question = DnsQuestion {
        domain,
        query_type: QueryType::A,
        query_class: QueryClass::IN,
    };

    DnsMessage { header, question }.encode()
}

// Builds a hard-coded sample DNS message for testing
// pub fn build_sample_message() -> Vec<u8> {
//     let header = build_header();
//     let question = build_question("dns.google.com");
//
//     header.iter().chain(question.iter()).copied().collect()
// }

// fn build_question(domain: &str) -> Vec<u8> {
//     let mut encoded_domain = encode_domain(domain);
//     let mut question = Vec::with_capacity(encoded_domain.len() + 4);
//     question.append(&mut encoded_domain);
//     question.append(&mut vec![0x00, 0x01, 0x00, 0x01]);
//     question
// }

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
