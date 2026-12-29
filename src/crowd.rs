//! Humeur de la foule : l'AssetFeed Sentiment Index (0-100, tiré de messages
//! publics), pour `fm-rs crowd`. Pour information, pas un signal. Aucune requête
//! sans ASSETFEED_API_KEY.

use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::i18n::Lang;
use crate::term;

pub const API_URL: &str = "https://api.assetfeed.com/api/v2/get_market_index";
const DAYS: u8 = 7;

#[derive(Debug, Serialize, PartialEq)]
pub struct Reading {
    pub symbol: String,
    pub value: f64,
    pub label: String,
    pub as_of: String,
    pub series: Vec<f64>,
}

#[derive(Debug, PartialEq)]
pub enum Failure {
    /// Rien pour ce symbole : on passe au suivant.
    NoData,
    /// Clé refusée, limite atteinte, service injoignable : on s'arrête.
    Stop(String),
}

/// Symbole CNBC → couples (classe, identifiant) à essayer. Vide pour les
/// indices, les contrats à terme et les places hors des États-Unis.
pub fn assets(symbol: &str) -> Vec<(&'static str, String)> {
    let s = symbol.trim().to_ascii_uppercase();
    if let Some(coin) = s.strip_suffix(".CM=") {
        return vec![("crypto", coin.to_string())];
    }
    if let Some(code) = s.strip_suffix('=') {
        if code.len() != 3 || !code.bytes().all(|b| b.is_ascii_uppercase()) {
            return Vec::new();
        }
        // Convention CNBC : « EUR= » est EUR/USD, « JPY= » est USD/JPY.
        let pair =
            if ["EUR", "GBP", "AUD", "NZD"].contains(&code) { format!("{code}-USD") } else { format!("USD-{code}") };
        return vec![("forex", pair)];
    }
    if s.is_empty() || s.starts_with(['.', '@']) || s.contains('-') || s.bytes().any(|b| b.is_ascii_digit()) {
        return Vec::new();
    }
    vec![("stock", s.clone()), ("etf", s)]
}

pub fn parse(symbol: &str, body: &str) -> Result<Reading, Failure> {
    let unreadable = || Failure::Stop("unreadable answer from AssetFeed".into());
    let root: Value = serde_json::from_str(body).map_err(|_| unreadable())?;
    let data = root.get("data").ok_or_else(unreadable)?;
    if data["insufficient_data"].as_bool() == Some(true) {
        return Err(Failure::NoData);
    }
    let Some(value) = data["current"]["value"].as_f64() else { return Err(Failure::NoData) };
    // Ces textes finissent dans le terminal : pas de séquences de contrôle.
    let clean = |v: &Value| v.as_str().unwrap_or_default().chars().filter(|c| !c.is_control()).collect::<String>();
    Ok(Reading {
        symbol: symbol.to_ascii_uppercase(),
        value,
        label: clean(&data["current"]["label"]),
        as_of: clean(&data["as_of"]),
        series: data["series"].as_array().into_iter().flatten().filter_map(|p| p["value"].as_f64()).collect(),
    })
}

fn get(base: &str, key: &str, class: &str, identifier: &str) -> Result<String, Failure> {
    // Sans redirection : la clé ne doit partir que vers cette adresse.
    let agent: ureq::Agent =
        ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(12))).max_redirects(0).build().into();
    let identifier: String = identifier.chars().filter(|c| c.is_ascii_alphanumeric() || "-.".contains(*c)).collect();
    let url = format!("{base}?class={class}&identifier={identifier}&days={DAYS}");
    let call = agent.get(&url).header("Authorization", &format!("Bearer {key}")).header("Accept", "application/json");
    match call.call() {
        Ok(mut resp) if resp.status().is_success() => {
            resp.body_mut().read_to_string().map_err(|e| Failure::Stop(e.to_string()))
        }
        Ok(resp) => Err(Failure::Stop(format!("AssetFeed answered HTTP {}", resp.status().as_u16()))),
        Err(ureq::Error::StatusCode(422)) => Err(Failure::NoData),
        Err(ureq::Error::StatusCode(401 | 403)) => Err(Failure::Stop("AssetFeed refused the API key".into())),
        Err(ureq::Error::StatusCode(402 | 429)) => Err(Failure::Stop("AssetFeed request limit reached".into())),
        Err(e) => Err(Failure::Stop(format!("AssetFeed: {e}"))),
    }
}

pub fn fetch(base: &str, key: &str, symbol: &str) -> Result<Reading, Failure> {
    for (class, identifier) in assets(symbol) {
        match get(base, key, class, &identifier).and_then(|body| parse(symbol, &body)) {
            Err(Failure::NoData) => continue,
            other => return other,
        }
    }
    Err(Failure::NoData)
}

pub fn table(readings: &[Reading], lang: Lang) -> String {
    let mut out = String::new();
    for r in readings {
        out.push_str(&format!(
            "{:<10}{:>3.0}/100  {:<14}{}  {}\n",
            r.symbol,
            r.value,
            r.label,
            r.as_of,
            term::sparkline(&r.series, r.series.len())
        ));
    }
    if !readings.is_empty() {
        out.push_str(lang.pick(
            "\nHumeur des messages publics (AssetFeed Sentiment Index). Pas un signal d'achat ou de vente.\n",
            "\nMood of public posts (AssetFeed Sentiment Index). Not a buy or sell signal.\n",
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    // Sept jours qui finissent avant-hier.
    fn body() -> String {
        let day = |ago: i64| {
            let z = crate::data::now() / 86_400 - ago + 719_468;
            let (era, doe) = (z / 146_097, z % 146_097);
            let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
            format!("{:04}-{m:02}-{d:02}", yoe + era * 400 + i64::from(m <= 2))
        };
        let series: Vec<Value> = (0..7).map(|i| serde_json::json!({"day": day(8 - i), "value": 55 + i})).collect();
        serde_json::json!({"success": true, "data": {
            "as_of": day(2), "current": {"value": 62, "label": "Bullish"}, "series": series
        }})
        .to_string()
    }

    /// Sert les réponses dans l'ordre et rend les requêtes reçues.
    fn server(replies: Vec<(u16, String)>) -> (String, thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/index", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            replies
                .into_iter()
                .map(|(status, body)| {
                    let (mut stream, _) = listener.accept().unwrap();
                    let mut request = Vec::new();
                    let mut chunk = [0u8; 1024];
                    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                        let n = stream.read(&mut chunk).unwrap();
                        assert!(n > 0, "requête incomplète");
                        request.extend_from_slice(&chunk[..n]);
                    }
                    write!(
                        stream,
                        "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nLocation: http://127.0.0.1:1/\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .unwrap();
                    String::from_utf8_lossy(&request).to_lowercase()
                })
                .collect()
        });
        (base, handle)
    }

    #[test]
    fn symboles_cnbc() {
        assert_eq!(assets("btc.cm="), [("crypto", "BTC".to_string())]);
        assert_eq!(assets("EUR="), [("forex", "EUR-USD".to_string())]);
        assert_eq!(assets("JPY="), [("forex", "USD-JPY".to_string())]);
        assert_eq!(assets("NVDA"), [("stock", "NVDA".to_string()), ("etf", "NVDA".to_string())]);
        for other in [".SPX", "@GC.1", "TTE-FR", "US10Y", ""] {
            assert!(assets(other).is_empty(), "{other}");
        }
    }

    #[test]
    fn lecture_sur_sept_jours() {
        let (base, handle) = server(vec![(200, body())]);
        let r = fetch(&base, "test-key", "NVDA").unwrap();
        assert_eq!((r.value, r.label.as_str(), r.series.len()), (62.0, "Bullish", 7));
        let requests = handle.join().unwrap();
        assert!(requests[0].starts_with("get /index?class=stock&identifier=nvda&days=7 "));
        assert!(requests[0].contains("authorization: bearer test-key"));
        let text = table(&[r], Lang::En);
        assert!(text.contains("62/100  Bullish") && text.contains("Not a buy or sell signal"));
    }

    #[test]
    fn etf_apres_422() {
        let (base, handle) = server(vec![(422, String::new()), (200, body())]);
        assert!(fetch(&base, "test-key", "SPY").is_ok());
        assert!(handle.join().unwrap()[1].contains("class=etf"));
    }

    #[test]
    fn refus_et_redirection_arretent() {
        for status in [302, 401, 402, 403, 429, 500] {
            let (base, handle) = server(vec![(status, String::new())]);
            let Err(Failure::Stop(message)) = fetch(&base, "test-key", "NVDA") else { panic!("{status}") };
            assert!(!message.contains("test-key"));
            assert_eq!(handle.join().unwrap().len(), 1);
        }
    }

    #[test]
    fn sans_donnees() {
        for body in [r#"{"data":{"insufficient_data":true}}"#, r#"{"data":{"current":{"value":null}}}"#] {
            assert_eq!(parse("X", body), Err(Failure::NoData));
        }
        assert!(matches!(parse("X", "<html>"), Err(Failure::Stop(_))));
    }
}
