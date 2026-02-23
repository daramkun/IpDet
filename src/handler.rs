use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use askama::Template;
use axum::extract::{ConnectInfo, Query, State};
use axum::response::{Html, IntoResponse};
use axum::http::HeaderMap;
use axum::Json;
use serde::{Deserialize, Serialize};

use crate::AppState;

fn country_names() -> HashMap<&'static str, &'static str> {
    let mut m = HashMap::new();
    m.insert("AD", "Andorra");
    m.insert("AE", "United Arab Emirates");
    m.insert("AF", "Afghanistan");
    m.insert("AG", "Antigua and Barbuda");
    m.insert("AL", "Albania");
    m.insert("AM", "Armenia");
    m.insert("AO", "Angola");
    m.insert("AR", "Argentina");
    m.insert("AT", "Austria");
    m.insert("AU", "Australia");
    m.insert("AZ", "Azerbaijan");
    m.insert("BA", "Bosnia and Herzegovina");
    m.insert("BB", "Barbados");
    m.insert("BD", "Bangladesh");
    m.insert("BE", "Belgium");
    m.insert("BF", "Burkina Faso");
    m.insert("BG", "Bulgaria");
    m.insert("BH", "Bahrain");
    m.insert("BI", "Burundi");
    m.insert("BJ", "Benin");
    m.insert("BN", "Brunei");
    m.insert("BO", "Bolivia");
    m.insert("BR", "Brazil");
    m.insert("BS", "Bahamas");
    m.insert("BT", "Bhutan");
    m.insert("BW", "Botswana");
    m.insert("BY", "Belarus");
    m.insert("BZ", "Belize");
    m.insert("CA", "Canada");
    m.insert("CD", "DR Congo");
    m.insert("CF", "Central African Republic");
    m.insert("CG", "Republic of the Congo");
    m.insert("CH", "Switzerland");
    m.insert("CI", "Ivory Coast");
    m.insert("CL", "Chile");
    m.insert("CM", "Cameroon");
    m.insert("CN", "China");
    m.insert("CO", "Colombia");
    m.insert("CR", "Costa Rica");
    m.insert("CU", "Cuba");
    m.insert("CV", "Cape Verde");
    m.insert("CY", "Cyprus");
    m.insert("CZ", "Czech Republic");
    m.insert("DE", "Germany");
    m.insert("DJ", "Djibouti");
    m.insert("DK", "Denmark");
    m.insert("DM", "Dominica");
    m.insert("DO", "Dominican Republic");
    m.insert("DZ", "Algeria");
    m.insert("EC", "Ecuador");
    m.insert("EE", "Estonia");
    m.insert("EG", "Egypt");
    m.insert("ER", "Eritrea");
    m.insert("ES", "Spain");
    m.insert("ET", "Ethiopia");
    m.insert("FI", "Finland");
    m.insert("FJ", "Fiji");
    m.insert("FM", "Micronesia");
    m.insert("FR", "France");
    m.insert("GA", "Gabon");
    m.insert("GB", "United Kingdom");
    m.insert("GD", "Grenada");
    m.insert("GE", "Georgia");
    m.insert("GH", "Ghana");
    m.insert("GM", "Gambia");
    m.insert("GN", "Guinea");
    m.insert("GQ", "Equatorial Guinea");
    m.insert("GR", "Greece");
    m.insert("GT", "Guatemala");
    m.insert("GW", "Guinea-Bissau");
    m.insert("GY", "Guyana");
    m.insert("HN", "Honduras");
    m.insert("HR", "Croatia");
    m.insert("HT", "Haiti");
    m.insert("HU", "Hungary");
    m.insert("ID", "Indonesia");
    m.insert("IE", "Ireland");
    m.insert("IL", "Israel");
    m.insert("IN", "India");
    m.insert("IQ", "Iraq");
    m.insert("IR", "Iran");
    m.insert("IS", "Iceland");
    m.insert("IT", "Italy");
    m.insert("JM", "Jamaica");
    m.insert("JO", "Jordan");
    m.insert("JP", "Japan");
    m.insert("KE", "Kenya");
    m.insert("KG", "Kyrgyzstan");
    m.insert("KH", "Cambodia");
    m.insert("KI", "Kiribati");
    m.insert("KM", "Comoros");
    m.insert("KN", "Saint Kitts and Nevis");
    m.insert("KP", "North Korea");
    m.insert("KR", "South Korea");
    m.insert("KW", "Kuwait");
    m.insert("KZ", "Kazakhstan");
    m.insert("LA", "Laos");
    m.insert("LB", "Lebanon");
    m.insert("LC", "Saint Lucia");
    m.insert("LI", "Liechtenstein");
    m.insert("LK", "Sri Lanka");
    m.insert("LR", "Liberia");
    m.insert("LS", "Lesotho");
    m.insert("LT", "Lithuania");
    m.insert("LU", "Luxembourg");
    m.insert("LV", "Latvia");
    m.insert("LY", "Libya");
    m.insert("MA", "Morocco");
    m.insert("MC", "Monaco");
    m.insert("MD", "Moldova");
    m.insert("ME", "Montenegro");
    m.insert("MG", "Madagascar");
    m.insert("MH", "Marshall Islands");
    m.insert("MK", "North Macedonia");
    m.insert("ML", "Mali");
    m.insert("MM", "Myanmar");
    m.insert("MN", "Mongolia");
    m.insert("MR", "Mauritania");
    m.insert("MT", "Malta");
    m.insert("MU", "Mauritius");
    m.insert("MV", "Maldives");
    m.insert("MW", "Malawi");
    m.insert("MX", "Mexico");
    m.insert("MY", "Malaysia");
    m.insert("MZ", "Mozambique");
    m.insert("NA", "Namibia");
    m.insert("NE", "Niger");
    m.insert("NG", "Nigeria");
    m.insert("NI", "Nicaragua");
    m.insert("NL", "Netherlands");
    m.insert("NO", "Norway");
    m.insert("NP", "Nepal");
    m.insert("NR", "Nauru");
    m.insert("NZ", "New Zealand");
    m.insert("OM", "Oman");
    m.insert("PA", "Panama");
    m.insert("PE", "Peru");
    m.insert("PG", "Papua New Guinea");
    m.insert("PH", "Philippines");
    m.insert("PK", "Pakistan");
    m.insert("PL", "Poland");
    m.insert("PT", "Portugal");
    m.insert("PW", "Palau");
    m.insert("PY", "Paraguay");
    m.insert("QA", "Qatar");
    m.insert("RO", "Romania");
    m.insert("RS", "Serbia");
    m.insert("RU", "Russia");
    m.insert("RW", "Rwanda");
    m.insert("SA", "Saudi Arabia");
    m.insert("SB", "Solomon Islands");
    m.insert("SC", "Seychelles");
    m.insert("SD", "Sudan");
    m.insert("SE", "Sweden");
    m.insert("SG", "Singapore");
    m.insert("SI", "Slovenia");
    m.insert("SK", "Slovakia");
    m.insert("SL", "Sierra Leone");
    m.insert("SM", "San Marino");
    m.insert("SN", "Senegal");
    m.insert("SO", "Somalia");
    m.insert("SR", "Suriname");
    m.insert("SS", "South Sudan");
    m.insert("ST", "Sao Tome and Principe");
    m.insert("SV", "El Salvador");
    m.insert("SY", "Syria");
    m.insert("SZ", "Eswatini");
    m.insert("TD", "Chad");
    m.insert("TG", "Togo");
    m.insert("TH", "Thailand");
    m.insert("TJ", "Tajikistan");
    m.insert("TL", "Timor-Leste");
    m.insert("TM", "Turkmenistan");
    m.insert("TN", "Tunisia");
    m.insert("TO", "Tonga");
    m.insert("TR", "Turkey");
    m.insert("TT", "Trinidad and Tobago");
    m.insert("TV", "Tuvalu");
    m.insert("TZ", "Tanzania");
    m.insert("UA", "Ukraine");
    m.insert("UG", "Uganda");
    m.insert("US", "United States");
    m.insert("UY", "Uruguay");
    m.insert("UZ", "Uzbekistan");
    m.insert("VA", "Vatican City");
    m.insert("VC", "Saint Vincent and the Grenadines");
    m.insert("VE", "Venezuela");
    m.insert("VN", "Vietnam");
    m.insert("VU", "Vanuatu");
    m.insert("WS", "Samoa");
    m.insert("YE", "Yemen");
    m.insert("ZA", "South Africa");
    m.insert("ZM", "Zambia");
    m.insert("ZW", "Zimbabwe");
    m
}

fn extract_ip(headers: &HeaderMap, socket_addr: SocketAddr) -> IpAddr {
    if let Some(val) = headers.get("x-real-ip") {
        if let Ok(s) = val.to_str() {
            if let Ok(ip) = s.trim().parse::<IpAddr>() {
                return ip;
            }
        }
    }
    if let Some(val) = headers.get("x-forwarded-for") {
        if let Ok(s) = val.to_str() {
            if let Some(first) = s.split(',').next() {
                if let Ok(ip) = first.trim().parse::<IpAddr>() {
                    return ip;
                }
            }
        }
    }
    socket_addr.ip()
}

#[derive(Serialize)]
pub struct IpInfo {
    pub ip: String,
    pub ip_version: u8,
    pub country_code: String,
    pub country_name: String,
    pub asn: u32,
    pub organization: String,
}

fn build_ip_info(ip: IpAddr, state: &AppState) -> IpInfo {
    let names = country_names();

    let (country_code, country_name) = state
        .country_db
        .lookup(ip)
        .map(|r| {
            let code = r.country_code.clone();
            let name = names.get(code.as_str()).unwrap_or(&"Unknown").to_string();
            (code, name)
        })
        .unwrap_or_else(|| ("ZZ".to_string(), "Unknown".to_string()));

    let (asn, organization) = state
        .asn_db
        .lookup(ip)
        .map(|r| (r.asn, r.organization.clone()))
        .unwrap_or((0, "Unknown".to_string()));

    let ip_version = match ip {
        IpAddr::V4(_) => 4,
        IpAddr::V6(_) => 6,
    };

    IpInfo {
        ip: ip.to_string(),
        ip_version,
        country_code,
        country_name,
        asn,
        organization,
    }
}

#[derive(Deserialize)]
pub struct IpOverride {
    ip: Option<String>,
}

pub async fn api_ip(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<IpOverride>,
) -> Json<IpInfo> {
    let ip = query.ip
        .as_deref()
        .and_then(|s| s.parse::<IpAddr>().ok())
        .unwrap_or_else(|| extract_ip(&headers, addr));
    Json(build_ip_info(ip, &state))
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    info: IpInfo,
}

pub async fn index(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<IpOverride>,
) -> impl IntoResponse {
    let ip = query.ip
        .as_deref()
        .and_then(|s| s.parse::<IpAddr>().ok())
        .unwrap_or_else(|| extract_ip(&headers, addr));
    let info = build_ip_info(ip, &state);
    let html = IndexTemplate { info }.render().unwrap_or_else(|_| String::from("<h1>Template error</h1>"));
    Html(html)
}
