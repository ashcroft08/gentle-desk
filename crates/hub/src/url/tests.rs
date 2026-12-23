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
