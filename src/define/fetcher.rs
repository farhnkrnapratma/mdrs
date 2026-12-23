use std::cell::RefCell;
use std::net::Ipv4Addr;

use url::{Host, Url};

/// Fetches the JSON that MDRS `get(url, path)` calls read.
///
/// The renderer validates each URL (https, no credentials, public host) and asks the
/// fetcher for each distinct URL once per document, at most ten times.
///
/// That check reads only the URL text, so a public name that resolves to a private address
/// passes it. A fetcher that runs on a server must resolve the name itself, refuse loopback,
/// private, link-local and carrier-grade NAT addresses, and not follow redirects, or check
/// every redirect target the same way.
pub trait Fetcher {
    /// Returns the JSON document at `url`, or an error message shown in the document.
    fn get(&self, url: &str) -> Result<serde_json::Value, String>;
}

impl<F> Fetcher for F
where
    F: Fn(&str) -> Result<serde_json::Value, String>,
{
    fn get(&self, url: &str) -> Result<serde_json::Value, String> {
        self(url)
    }
}

/// A fetcher for contexts without network access: every `get()` call fails.
pub struct NoFetcher;

impl Fetcher for NoFetcher {
    fn get(&self, _url: &str) -> Result<serde_json::Value, String> {
        Err("Network access is unavailable in this context.".to_owned())
    }
}

pub(crate) const MAX_GET_URLS: usize = 10;

type Response = Result<serde_json::Value, String>;

pub(crate) struct DocumentFetcher<'a> {
    inner: &'a dyn Fetcher,
    requests: RefCell<Vec<(String, Response)>>,
}

impl<'a> DocumentFetcher<'a> {
    pub(crate) fn new(inner: &'a dyn Fetcher) -> Self {
        Self {
            inner,
            requests: RefCell::new(Vec::new()),
        }
    }

    pub(crate) fn urls(&self) -> Vec<String> {
        self.requests
            .borrow()
            .iter()
            .map(|(url, _)| url.clone())
            .collect()
    }

    pub(super) fn get(&self, value: &str) -> Response {
        let url = check_get_url(value)?;
        if let Some((_, response)) = self.requests.borrow().iter().find(|(seen, _)| *seen == url) {
            return response.clone();
        }
        if self.requests.borrow().len() >= MAX_GET_URLS {
            return Err(format!(
                "A document can call get() with at most {MAX_GET_URLS} different URLs"
            ));
        }
        let response = self.inner.get(&url);
        self.requests.borrow_mut().push((url, response.clone()));
        response
    }
}

fn is_private_ipv4(address: Ipv4Addr) -> bool {
    let [a, b, ..] = address.octets();
    a == 0
        || a == 10
        || a == 127
        || a >= 224
        || (a == 100 && (64..=127).contains(&b))
        || (a == 169 && b == 254)
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
}

fn is_public_host(host: Option<Host<&str>>) -> bool {
    match host {
        Some(Host::Domain(domain)) => {
            let domain = domain.to_ascii_lowercase();
            let domain = domain.strip_suffix('.').unwrap_or(&domain);
            domain != "localhost" && !domain.ends_with(".localhost")
        }
        Some(Host::Ipv4(address)) => !is_private_ipv4(address),
        Some(Host::Ipv6(_)) | None => false,
    }
}

pub(crate) fn check_get_url(value: &str) -> Result<String, String> {
    let url = Url::parse(value).map_err(|_| format!("get() URL '{value}' is not a valid URL"))?;
    if url.scheme() != "https" {
        return Err(format!("get() URL '{value}' must use https"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(format!("get() URL '{value}' must not contain credentials"));
    }
    if !is_public_host(url.host()) {
        return Err(format!("get() URL '{value}' must point to a public host"));
    }
    Ok(url.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_get_urls() {
        assert_eq!(
            check_get_url("https://Example.com/a b"),
            Ok("https://example.com/a%20b".to_owned())
        );
        assert_eq!(
            check_get_url("nope"),
            Err("get() URL 'nope' is not a valid URL".to_owned())
        );
        assert_eq!(
            check_get_url("http://example.com"),
            Err("get() URL 'http://example.com' must use https".to_owned())
        );
        assert_eq!(
            check_get_url("https://u:p@example.com"),
            Err("get() URL 'https://u:p@example.com' must not contain credentials".to_owned())
        );
        for host in [
            "localhost",
            "a.localhost.",
            "[::1]",
            "0.1.2.3",
            "10.0.0.1",
            "127.0.0.1",
            "0x7f.1",
            "224.0.0.1",
            "100.64.0.1",
            "169.254.1.1",
            "172.16.0.1",
            "192.168.1.1",
        ] {
            let url = format!("https://{host}/x");
            assert!(
                check_get_url(&url)
                    .unwrap_err()
                    .ends_with("must point to a public host"),
                "{host}"
            );
        }
        for host in [
            "8.8.8.8",
            "100.128.0.1",
            "172.32.0.1",
            "169.1.1.1",
            "192.1.1.1",
        ] {
            assert!(check_get_url(&format!("https://{host}/")).is_ok(), "{host}");
        }
        assert!(!is_public_host(None));
    }

    #[test]
    fn caches_each_url_and_limits_the_count() {
        let calls = std::cell::Cell::new(0);
        let fetch = |url: &str| {
            calls.set(calls.get() + 1);
            if url.ends_with("/bad") {
                Err("boom".to_owned())
            } else {
                Ok(serde_json::json!({ "url": url }))
            }
        };
        let fetcher = DocumentFetcher::new(&fetch);
        assert_eq!(fetcher.get("https://a.example/bad"), Err("boom".to_owned()));
        assert_eq!(fetcher.get("https://a.example/bad"), Err("boom".to_owned()));
        for index in 1..MAX_GET_URLS {
            assert!(fetcher.get(&format!("https://a.example/{index}")).is_ok());
        }
        assert_eq!(calls.get(), MAX_GET_URLS);
        assert_eq!(fetcher.urls().len(), MAX_GET_URLS);
        assert_eq!(fetcher.urls()[0], "https://a.example/bad");
        assert_eq!(
            fetcher.get("https://a.example/more"),
            Err("A document can call get() with at most 10 different URLs".to_owned())
        );
        assert_eq!(
            NoFetcher.get("https://a.example/"),
            Err("Network access is unavailable in this context.".to_owned())
        );
    }
}
