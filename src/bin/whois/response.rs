use anyhow::{Context, anyhow, bail};
use jiff::civil::Date;

#[derive(Debug, Default)]
pub struct Response {
    pub refer: Option<String>,
    pub domain: String,
    pub organization: Organization,
    pub contacts: Vec<Contact>,
    pub nameservers: Vec<String>,
    pub ds_rdata: String,
    pub whois: String,
    pub status: String,
    pub remarks: String,
    pub created: Date,
    pub changed: Date,
    pub source: String,
    pub unparsed: String,
}

impl Response {
    pub fn parse(response_str: &str) -> anyhow::Result<Self> {
        let mut parser = Parser::default();
        response_str
            .lines()
            .try_for_each(|line| parser.parse_line(line))?;
        Ok(parser.response)
    }
}

#[derive(Debug, Default)]
pub struct Organization {
    name: String,
    address: Vec<String>,
}

#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct Contact {
    role: String,
    name: String,
    organization: Organization,
    phone: String,
    fax_no: String,
    email: String,
}

#[derive(Debug, Default)]
struct Parser {
    response: Response,
    state: ParserState,
}

impl Parser {
    fn parse_line(&mut self, line: &str) -> anyhow::Result<()> {
        if line.starts_with('%') {
            return Ok(());
        }

        match self.state {
            ParserState::Org => self.parse_org_line(line),
            ParserState::Contact => self.parse_contact_line(line),
            ParserState::Single if line.trim().is_empty() => Ok(()),
            ParserState::Single => self.parse_single_line(line),
        }
    }

    fn parse_org_line(&mut self, line: &str) -> anyhow::Result<()> {
        if line.trim().is_empty() {
            self.state = ParserState::Single;
            Ok(())
        } else if let Some(address_line) = line.strip_prefix("address:") {
            self.response
                .organization
                .address
                .push(address_line.trim().to_string());
            Ok(())
        } else {
            bail!("unrecognized line while parsing org: {line}")
        }
    }

    fn parse_contact_line(&mut self, line: &str) -> anyhow::Result<()> {
        if line.trim().is_empty() {
            self.state = ParserState::Single;
            return Ok(());
        }

        let last_contact = self
            .response
            .contacts
            .last_mut()
            .ok_or(anyhow!("must've started parsing a contact"))?;

        if let Some(name_line) = line.strip_prefix("name:") {
            last_contact.name = name_line.trim().to_string();
        } else if let Some(fax_line) = line.strip_prefix("fax-no:") {
            last_contact.fax_no = fax_line.trim().to_string();
        } else if let Some(phone_line) = line.strip_prefix("phone:") {
            last_contact.phone = phone_line.trim().to_string();
        } else if let Some(email_line) = line.strip_prefix("e-mail:") {
            last_contact.email = email_line.trim().to_string();
        } else if let Some(address_line) = line.strip_prefix("organisation:") {
            last_contact.organization.name = address_line.trim().to_string();
        } else if let Some(address_line) = line.strip_prefix("address:") {
            last_contact
                .organization
                .address
                .push(address_line.trim().to_string());
        } else {
            bail!("unrecognized line while parsing contact: {line}");
        }

        Ok(())
    }

    fn parse_single_line(&mut self, line: &str) -> anyhow::Result<()> {
        if let Some(org_first_line) = line.strip_prefix("organisation:") {
            self.response.organization.name = org_first_line.trim().to_string();
            self.state = ParserState::Org;
        } else if let Some(contact_first_line) = line.strip_prefix("contact:") {
            let contact = Contact {
                role: contact_first_line.trim().to_string(),
                ..Default::default()
            };
            self.response.contacts.push(contact);
            self.state = ParserState::Contact;
        } else if let Some(refer_line) = strip_refer_line(line) {
            self.response.refer = Some(refer_line.trim().to_string());
        } else if let Some(domain_line) = line.strip_prefix("domain:") {
            self.response.domain = domain_line.trim().to_string();
        } else if let Some(source_line) = line.strip_prefix("source:") {
            self.response.source = source_line.trim().to_string();
        } else if let Some(whois_line) = line.strip_prefix("whois:") {
            self.response.whois = whois_line.trim().to_string();
        } else if let Some(remarks_line) = line.strip_prefix("remarks:") {
            self.response.remarks = remarks_line.trim().to_string();
        } else if let Some(status_line) = line.strip_prefix("status:") {
            self.response.status = status_line.trim().to_string();
        } else if let Some(rdata_line) = line.strip_prefix("ds-rdata:") {
            self.response.ds_rdata = rdata_line.trim().to_string();
        } else if let Some(nserver_line) = line.strip_prefix("nserver:") {
            self.response
                .nameservers
                .push(nserver_line.trim().to_string());
        } else if let Some(created_line) = line.strip_prefix("created:") {
            let created = Date::strptime("%Y-%m-%d", created_line.trim())
                .context("couldn't parse created date")?;
            self.response.created = created;
        } else if let Some(changed_line) = line.strip_prefix("changed:") {
            let changed = Date::strptime("%Y-%m-%d", changed_line.trim())
                .context("couldn't parse changed date")?;
            self.response.changed = changed;
        } else {
            self.response.unparsed.push_str(line);
            self.response.unparsed.push('\n');
        }

        Ok(())
    }
}

fn strip_refer_line(line: &str) -> Option<&str> {
    let prefixes = [
        "refer:",
        "Whois Server:",
        "Registrar WHOIS Server:",
        "ReferralServer:  whois://",
        "ReferralServer:  rwhois://",
        "descr:          region. Please query",
    ];

    for prefix in prefixes {
        if let Some(refer_line) = line.trim().strip_prefix(prefix) {
            return Some(refer_line);
        }
    }

    None
}

#[derive(Debug, Default)]
enum ParserState {
    /// Parsing a single line (e.g,. refer, whois, etc.)
    #[default]
    Single,

    /// Parsing a contact block
    Contact,

    /// Parsing an organization block
    Org,
}
