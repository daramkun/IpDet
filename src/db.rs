use std::net::IpAddr;
use std::path::Path;

fn ip_to_u128(ip: IpAddr) -> u128 {
    match ip {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            u32::from_be_bytes(octets) as u128
        }
        IpAddr::V6(v6) => u128::from_be_bytes(v6.octets()),
    }
}

fn parse_ip_to_u128(s: &str) -> Option<u128> {
    s.trim().parse::<IpAddr>().ok().map(ip_to_u128)
}

pub struct AsnRecord {
    pub start: u128,
    pub end: u128,
    pub asn: u32,
    pub organization: String,
}

pub struct CountryRecord {
    pub start: u128,
    pub end: u128,
    pub country_code: String,
}

pub struct AsnDb {
    records: Vec<AsnRecord>,
}

pub struct CountryDb {
    records: Vec<CountryRecord>,
}

impl AsnDb {
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut records = Vec::new();
        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_path(path)?;

        for result in rdr.records() {
            let record = result?;
            let start_str = record.get(0).unwrap_or("").trim();
            let end_str = record.get(1).unwrap_or("").trim();
            let asn_str = record.get(2).unwrap_or("").trim();
            let org = record.get(3).unwrap_or("").trim().to_string();

            let (Some(start), Some(end)) = (parse_ip_to_u128(start_str), parse_ip_to_u128(end_str)) else {
                continue;
            };

            let asn = asn_str
                .trim_start_matches("AS")
                .trim_start_matches("as")
                .parse::<u32>()
                .unwrap_or(0);

            records.push(AsnRecord { start, end, asn, organization: org });
        }

        records.sort_unstable_by_key(|r| r.start);
        Ok(Self { records })
    }

    pub fn lookup(&self, ip: IpAddr) -> Option<&AsnRecord> {
        let num = ip_to_u128(ip);
        if self.records.is_empty() {
            return None;
        }
        let idx = self.records.partition_point(|r| r.start <= num);
        if idx == 0 {
            return None;
        }
        let record = &self.records[idx - 1];
        if record.end >= num {
            Some(record)
        } else {
            None
        }
    }
}

impl CountryDb {
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut records = Vec::new();
        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_path(path)?;

        for result in rdr.records() {
            let record = result?;
            let start_str = record.get(0).unwrap_or("").trim();
            let end_str = record.get(1).unwrap_or("").trim();
            let country = record.get(2).unwrap_or("").trim().to_string();

            let (Some(start), Some(end)) = (parse_ip_to_u128(start_str), parse_ip_to_u128(end_str)) else {
                continue;
            };

            records.push(CountryRecord { start, end, country_code: country });
        }

        records.sort_unstable_by_key(|r| r.start);
        Ok(Self { records })
    }

    pub fn lookup(&self, ip: IpAddr) -> Option<&CountryRecord> {
        let num = ip_to_u128(ip);
        if self.records.is_empty() {
            return None;
        }
        let idx = self.records.partition_point(|r| r.start <= num);
        if idx == 0 {
            return None;
        }
        let record = &self.records[idx - 1];
        if record.end >= num {
            Some(record)
        } else {
            None
        }
    }
}
