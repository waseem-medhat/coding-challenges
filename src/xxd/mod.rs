use std::io::{Read, Write};

const BUF_SIZE: usize = 16;
const CHUNK_SIZE: usize = 2;

/// Performs the basic hex dump matching the default `xxd` output
///
/// # Errors
///
/// Returns an error if there are problems reading or writing
pub fn dump(bytes: &mut impl Read, writer: &mut impl Write) -> anyhow::Result<()> {
    let mut buf = [0u8; BUF_SIZE];
    let mut offset: usize = 0;
    loop {
        let n_bytes_read = bytes.read(&mut buf)?;
        if n_bytes_read == 0 {
            break Ok(());
        }

        write!(writer, "{offset:08x}:")?;

        // print hex
        for (i, byte) in buf.iter().enumerate() {
            if i.is_multiple_of(CHUNK_SIZE) {
                write!(writer, " ")?;
            }
            if i >= n_bytes_read {
                // we passed the end of buf: print spaces for the remaining row
                write!(writer, "  ")?;
            } else {
                write!(writer, "{byte:02x}")?;
            }
        }

        // print text
        print!("  ");
        for (i, byte) in buf.iter().enumerate() {
            if i >= n_bytes_read {
                // we passed the end of buf: print spaces for the remaining row
                write!(writer, " ")?;
            } else if byte.is_ascii_alphanumeric() || byte.is_ascii_punctuation() || *byte == b' ' {
                write!(writer, "{}", *byte as char)?;
            } else {
                write!(writer, ".")?;
            }
        }

        writeln!(writer)?;
        offset += n_bytes_read;
    }
}
