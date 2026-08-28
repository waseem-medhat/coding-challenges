//! Representation of resource records, types, and classes
//!
//! Reference:
//!
//! [4.1.3. Resource record format](https://datatracker.ietf.org/doc/html/rfc1035#autoid-43)

use std::{
    fmt::Display,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
};

use anyhow::anyhow;
use clap::ValueEnum;

use crate::domain;

/// A wrapper around the DNS resource record format to represent different types of records
#[derive(Debug)]
pub enum Record {
    A(ARecord),
    Aaaa(AaaaRecord),
    Ns(NsRecord),
    Soa(SoaRecord),
}

#[derive(Debug)]
pub struct ARecord {
    domain: String,
    ttl: u32,
    address: Ipv4Addr,
}

#[derive(Debug)]
pub struct NsRecord {
    domain: String,
    ttl: u32,
    ns_domain: String,
}

#[derive(Debug)]
pub struct AaaaRecord {
    domain: String,
    ttl: u32,
    address: Ipv6Addr,
}

#[derive(Debug)]
pub struct SoaRecord {
    mname: String,
    rname: String,
    ttl: u32,
}

impl Record {
    pub fn from_bytes(bytes: &[u8], record_offset: usize) -> anyhow::Result<(Self, usize)> {
        let mut offset = record_offset;

        let (domain, n_domain_bytes) = domain::decode(bytes, offset);
        offset += n_domain_bytes;

        let record_type = RecordType::from_byte(bytes[offset + 1])?;
        offset += 2;

        let record_class = RecordClass::from_byte(bytes[offset + 1])?;
        offset += 2;

        let ttl_bytes = bytes[offset..offset + 4]
            .as_array::<4>()
            .expect("must find ttl bytes");
        let ttl = u32::from_be_bytes(*ttl_bytes);
        offset += 4;

        let data_len = u16::from_be_bytes([bytes[offset], bytes[offset + 1]]);
        offset += 2;

        // data offset might be needed to domain names in NS records
        let mut data_offset = offset;
        let data = bytes[offset..(offset + data_len as usize)].to_vec();
        offset += data_len as usize;

        let record = match (record_type, record_class) {
            (RecordType::A, RecordClass::IN) => {
                if data_len != 4 {
                    return Err(anyhow!("got A record with data length {data_len}"));
                }
                Self::A(ARecord {
                    domain,
                    address: Ipv4Addr::new(data[0], data[1], data[2], data[3]),
                    ttl,
                })
            }

            (RecordType::Aaaa, RecordClass::IN) => {
                if data_len != 16 {
                    return Err(anyhow!("got AAAA record with data length {data_len}"));
                }
                let ip_octets: [u8; 16] = data[..16].try_into()?;
                Self::Aaaa(AaaaRecord {
                    domain,
                    address: Ipv6Addr::from_octets(ip_octets),
                    ttl,
                })
            }

            (RecordType::Soa, RecordClass::IN) => {
                let (mname, mname_bytes) = domain::decode(bytes, data_offset);
                data_offset += mname_bytes;
                let (rname, _rname_bytes) = domain::decode(bytes, data_offset);
                Self::Soa(SoaRecord { mname, rname, ttl })
            }

            (RecordType::Ns, RecordClass::IN) => {
                let (ns_domain, _) = domain::decode(bytes, data_offset);
                Self::Ns(NsRecord {
                    domain,
                    ttl,
                    ns_domain,
                })
            }
        };
        Ok((record, offset - record_offset))
    }

    /// Gets the IP address from the given record
    pub fn ip(&self) -> Option<IpAddr> {
        match self {
            Record::A(ARecord { address, .. }) => Some(IpAddr::V4(*address)),
            Self::Aaaa(AaaaRecord { address, .. }) => Some(IpAddr::V6(*address)),
            Self::Ns(_) | Self::Soa(_) => None,
        }
    }

    /// Gets the domain name from the given record
    pub fn domain(&self) -> &String {
        match self {
            Record::A(ARecord { domain, .. })
            | Self::Aaaa(AaaaRecord { domain, .. })
            | Self::Ns(NsRecord { domain, .. }) => domain,
            Record::Soa(SoaRecord { mname, .. }) => mname,
        }
    }

    /// Gets the name server domain name from the given record if it's NS
    pub fn ns_domain(&self) -> Option<&String> {
        match self {
            Record::A(_) | Self::Aaaa(_) | Self::Soa(_) => None,
            Self::Ns(NsRecord { ns_domain, .. }) => Some(ns_domain),
        }
    }
}

impl Display for Record {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Record::A(ARecord {
                domain,
                address,
                ttl,
            }) => write!(f, "{domain}\t{ttl}\tA\t{address}"),
            Record::Aaaa(AaaaRecord {
                domain,
                address,
                ttl,
            }) => write!(f, "{domain}\t{ttl}\tAAAA\t{address}"),
            Record::Ns(NsRecord {
                domain,
                ns_domain,
                ttl,
            }) => write!(f, "{domain}\t{ttl}\tNS\t{ns_domain}"),
            Record::Soa(SoaRecord { mname, rname, ttl }) => {
                write!(f, "{mname}\t{rname}\t{ttl}\tSOA")
            }
        }
    }
}

/// Type of query or resource record.
///
/// Currently has a subset of TYPE/QTYPE variants and is used interchangeably for both types.
///
/// Reference:
///
/// [3.2.2. TYPE values](https://datatracker.ietf.org/doc/html/rfc1035#section-3.2.2)
#[derive(Clone, Debug, ValueEnum)]
pub enum RecordType {
    A,
    Ns,
    Soa,
    Aaaa,
}

impl RecordType {
    pub fn from_byte(byte: u8) -> anyhow::Result<Self> {
        match byte {
            1 => Ok(Self::A),
            2 => Ok(Self::Ns),
            6 => Ok(Self::Soa),
            28 => Ok(Self::Aaaa),
            _ => Err(anyhow!("invalid or unsupported record type: {byte}")),
        }
    }

    pub fn to_bytes(&self) -> [u8; 2] {
        let code: u16 = match self {
            RecordType::A => 1,
            RecordType::Ns => 2,
            RecordType::Soa => 6,
            RecordType::Aaaa => 28,
        };
        code.to_be_bytes()
    }
}

impl Display for RecordType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let record_type_str = match self {
            Self::A => "A",
            Self::Ns => "NS",
            Self::Soa => "SOA",
            Self::Aaaa => "AAAA",
        };
        write!(f, "{record_type_str}")
    }
}

/// Class of query or resource record.
///
/// Currently has a subset of CLASS/QCLASS variants and is used interchangeably for both types.
///
/// Reference:
///
/// [3.2.4. CLASS values](https://datatracker.ietf.org/doc/html/rfc1035#section-3.2.4)
#[derive(Debug)]
pub enum RecordClass {
    IN,
}

impl RecordClass {
    pub fn from_byte(byte: u8) -> anyhow::Result<Self> {
        match byte {
            1 => Ok(Self::IN),
            _ => Err(anyhow!("invalid or unsupported record class: {byte}")),
        }
    }
    pub fn to_bytes(&self) -> [u8; 2] {
        let code: u16 = match self {
            RecordClass::IN => 1,
        };
        code.to_be_bytes()
    }
}
