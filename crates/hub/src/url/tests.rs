use super::TailnetUrl;
use crate::error::HubError;

#[test]
fn accepts_https_and_normalizes_trailing_slash() {
    let base = TailnetUrl::parse("https://laptop.tailnet.ts.net/").expect("url");
    assert_eq!(base.as_str(), "https://laptop.tailnet.ts.net");
    let with_port = TailnetUrl::parse("https://laptop.tailnet.ts.net:8443").expect("url");
    assert_eq!(with_port.as_str(), "https://laptop.tailnet.ts.net:8443");
}

#[test]
fn rejects_everything_but_https() {
    for bad in [
        "http://laptop.tailnet.ts.net",
        "ftp://laptop.tailnet.ts.net",
        "laptop.tailnet.ts.net",
        "https://",
        "https:///path",
        "https://user@host",
        "https://host/path?x=1",
        "https://host/path#frag",
        "https://host/../x",
        "https://host\n",
        "https://host name",
        "https://host:",
        "https://host:notaport",
    ] {
        assert_eq!(
            TailnetUrl::parse(bad),
            Err(HubError::InvalidTailnetUrl),
            "{bad:?}"
        );
    }
}

#[test]
fn rejects_ports_outside_the_16_bit_range() {
    for bad in [
        "https://laptop.tailnet.ts.net:0",
        "https://laptop.tailnet.ts.net:65536",
        "https://laptop.tailnet.ts.net:99999999999",
    ] {
        assert_eq!(
            TailnetUrl::parse(bad),
            Err(HubError::InvalidTailnetUrl),
            "{bad:?}"
        );
    }
    assert!(TailnetUrl::parse("https://laptop.tailnet.ts.net:65535").is_ok());
}

#[test]
fn rejects_hosts_with_no_alphanumeric_label() {
    for bad in [
        "https://.",
        "https://..",
        "https://-",
        "https://-.-",
        "https://a..b",
        "https://laptop.-",
    ] {
        assert_eq!(
            TailnetUrl::parse(bad),
            Err(HubError::InvalidTailnetUrl),
            "{bad:?}"
        );
    }
}

#[test]
fn accepts_a_canonical_trailing_dot_host() {
    let base = TailnetUrl::parse("https://laptop.tailnet.ts.net./").expect("url");
    assert_eq!(base.as_str(), "https://laptop.tailnet.ts.net.");
    assert_eq!(
        TailnetUrl::parse("https://laptop.tailnet.ts.net.."),
        Err(HubError::InvalidTailnetUrl)
    );
}
