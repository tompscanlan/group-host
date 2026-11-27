//! The config the environment gives, and what it refuses.

use group_host::config::Config;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

fn config(vars: &[(&str, &str)]) -> anyhow::Result<Config> {
    let vars: HashMap<String, String> = vars
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    Config::from(|name| vars.get(name).cloned())
}

#[test]
fn defaults_serve_localhost() {
    let c = config(&[]).unwrap();
    assert_eq!(c.port, 2600);
    assert_eq!(c.public_url, "http://localhost:2600");
    assert_eq!(c.service_did, "did:web:localhost%3A2600");
    assert_eq!(c.handle_domain, ".test");
    assert_eq!(c.data_dir, std::path::PathBuf::from("data"));
    assert_eq!(c.did_web_scheme, "https");
    assert!(c.group_founders.is_empty());
    assert_eq!(
        c.handle_resolvers,
        ["well-known:https", "https://public.api.bsky.app"]
    );
    assert_eq!(c.console_url, "http://localhost:2600");
    assert_eq!(c.dns_over_https, "https://cloudflare-dns.com/dns-query");
    assert!(c.provisioning_clients.is_empty());
}

#[test]
fn the_environment_names_the_host() {
    let c = config(&[
        ("PORT", "8080"),
        ("PUBLIC_URL", "https://groups.example.com/"),
        ("HANDLE_DOMAIN", ".groups.example.com"),
        ("DATA_DIR", "/var/lib/group-host"),
    ])
    .unwrap();
    assert_eq!(c.port, 8080);
    assert_eq!(c.public_url, "https://groups.example.com");
    assert_eq!(c.service_did, "did:web:groups.example.com");
    assert_eq!(c.handle_domain, ".groups.example.com");

    let c = config(&[
        ("SERVICE_DID", "did:web:other.example"),
        ("DID_WEB_SCHEME", "http"),
        ("GROUP_FOUNDERS", "did:plc:a, did:plc:b,"),
        ("HANDLE_RESOLVERS", "https://resolver.example/, /"),
        ("PDS_CRAWLERS", "https://relay.example/"),
        ("DID_WEB_HOSTS", "grain.social=127.0.0.1:2584, "),
        ("DNS_OVER_HTTPS", "https://dns.google/resolve"),
    ])
    .unwrap();
    // A service's URL is taken without its trailing slash.
    assert_eq!(c.handle_resolvers, ["https://resolver.example"]);
    assert_eq!(c.crawlers, ["https://relay.example"]);
    assert_eq!(c.group_founders, ["did:plc:a", "did:plc:b"]);
    assert_eq!(c.service_did, "did:web:other.example");
    assert_eq!(c.did_web_scheme, "http");
    assert_eq!(
        c.did_web_hosts,
        [("grain.social".to_string(), "127.0.0.1:2584".to_string())].into()
    );
    assert_eq!(c.dns_over_https, "https://dns.google/resolve");
    let c = config(&[
        ("CONSOLE_URL", "https://console.example.com/"),
        (
            "PROVISIONING_CLIENTS",
            "https://app.example/client.json, https://app.example/, *",
        ),
    ])
    .unwrap();
    assert_eq!(c.console_url, "https://console.example.com");
    // A client id is as written: one may end in a slash.
    assert_eq!(
        c.provisioning_clients,
        [
            "https://app.example/client.json",
            "https://app.example/",
            "*"
        ]
    );
}

#[test]
fn refuses_what_does_not_read() {
    let err = |vars| config(vars).unwrap_err().to_string();
    assert_eq!(err(&[("PORT", "eighty")]), "PORT is no port: eighty");
    assert_eq!(
        err(&[("PUBLIC_URL", "ftp://example.com")]),
        "PUBLIC_URL is no origin: ftp://example.com"
    );
    assert_eq!(
        err(&[("PUBLIC_URL", "https://example.com/path")]),
        "PUBLIC_URL is no origin: https://example.com/path"
    );
    assert_eq!(
        err(&[("PUBLIC_URL", "https://a..example")]),
        "not a host, with a port if any: a..example"
    );
    assert_eq!(
        err(&[("BLOB_UPLOAD_LIMIT", "lots")]),
        "BLOB_UPLOAD_LIMIT is no number of bytes: lots"
    );
    assert_eq!(
        err(&[("DID_WEB_SCHEME", "ftp")]),
        "DID_WEB_SCHEME is https or http, not ftp"
    );
    assert_eq!(
        err(&[("DID_WEB_HOSTS", "grain.social")]),
        "DID_WEB_HOSTS is host=address pairs, not grain.social"
    );
    assert_eq!(
        err(&[("HANDLE_DOMAIN", "example.com")]),
        "HANDLE_DOMAIN starts with a dot: .example.com"
    );
    assert_eq!(
        err(&[("CONSOLE_URL", "console")]),
        "CONSOLE_URL is no URL: console"
    );
    assert_eq!(
        err(&[("DNS_OVER_HTTPS", "dns")]),
        "DNS_OVER_HTTPS is no URL: dns"
    );
}

#[test]
fn a_handle_is_looked_for_where_the_directory_is() {
    let typeahead = "https://typeahead.waow.tech/xrpc/tech.waow.typeahead.searchActors";
    assert_eq!(config(&[]).unwrap().actor_search, typeahead);
    let own = config(&[("PLC_URL", "http://plc.next.test")]).unwrap();
    assert_eq!(own.actor_search, "plc");
    let told = [
        ("PLC_URL", "http://plc.next.test"),
        ("ACTOR_SEARCH", "https://find.test/x"),
    ];
    assert_eq!(config(&told).unwrap().actor_search, "https://find.test/x");
    assert_eq!(
        config(&[("ACTOR_SEARCH", "plc")]).unwrap().actor_search,
        "plc"
    );
    let refused = config(&[("ACTOR_SEARCH", "somewhere")]).unwrap_err();
    assert!(refused.to_string().contains("ACTOR_SEARCH"), "{refused}");
}

#[test]
fn someone_signs_up_at_bluesky_unless_told() {
    assert_eq!(config(&[]).unwrap().signup_pds, "https://bsky.social");
    let told = config(&[("SIGNUP_PDS", "https://pds.next.test/")]).unwrap();
    assert_eq!(told.signup_pds, "https://pds.next.test");
    let refused = config(&[("SIGNUP_PDS", "not a url")]).unwrap_err();
    assert!(refused.to_string().contains("SIGNUP_PDS"), "{refused}");
}

#[test]
fn its_admins_and_how_many_lines_it_keeps() {
    let c = config(&[]).unwrap();
    assert!(c.host_admins.is_empty());
    assert_eq!(c.logs_keep, 500_000);
    let c = config(&[
        ("HOST_ADMINS", "did:plc:a, did:plc:b,"),
        ("LOGS_KEEP", "10"),
    ])
    .unwrap();
    assert_eq!(c.host_admins, ["did:plc:a", "did:plc:b"]);
    assert_eq!(c.logs_keep, 10);
    let refused = config(&[("LOGS_KEEP", "many")]).unwrap_err();
    assert_eq!(refused.to_string(), "LOGS_KEEP is no number of lines: many");
}

#[test]
fn rate_limits_are_on_unless_turned_off() {
    assert!(config(&[]).unwrap().rate_limits);
    assert!(config(&[("RATE_LIMITS", "on")]).unwrap().rate_limits);
    assert!(!config(&[("RATE_LIMITS", "off")]).unwrap().rate_limits);
    let refused = config(&[("RATE_LIMITS", "maybe")]).unwrap_err();
    assert_eq!(refused.to_string(), "RATE_LIMITS is on or off, not maybe");
}

/// A certificate authority of a network of test servers.
const CA: &str = "-----BEGIN CERTIFICATE-----
MIIBoDCCAUegAwIBAgIUFiWk6VsiYntfK3Klbgd7Le3UVCcwCgYIKoZIzj0EAwIw
HTEbMBkGA1UEAwwSZ3JvdXAgaG9zdCB0ZXN0IENBMCAXDTI2MTEyNjE1MjYxMloY
DzIxMjYxMTAyMTUyNjEyWjAdMRswGQYDVQQDDBJncm91cCBob3N0IHRlc3QgQ0Ew
WTATBgcqhkjOPQIBBggqhkjOPQMBBwNCAARA2IrVn8Hy4K3TpKiVCOXMOK09/Ym0
EUUGtY+rghLCsQZOf9U+NdAZyKkdVSAfor/qFELrmpRje57UWT5YZyHuo2MwYTAd
BgNVHQ4EFgQU2pmOFkgvIjUxjoVPYESohoNkdo8wHwYDVR0jBBgwFoAU2pmOFkgv
IjUxjoVPYESohoNkdo8wDwYDVR0TAQH/BAUwAwEB/zAOBgNVHQ8BAf8EBAMCAQYw
CgYIKoZIzj0EAwIDRwAwRAIgJT+ZFlEm5j1o3+eG75kBfs8oTVZ6qxQVqLr1qZRx
5+UCID6npmthZ1+iFzvMbwLyjYgV2A1EYIkoRquw2F7luBxB
-----END CERTIFICATE-----
";

#[test]
fn a_test_network_names_its_own_certificate_authority_and_addresses() {
    let none = config(&[]).unwrap();
    assert!(none.extra_ca_certs.is_none() && !none.private_addresses);
    group_host::trust(&none).unwrap();
    // Empty, as a compose file passes one left unset, it names none.
    let empty = config(&[("EXTRA_CA_CERTS", "")]).unwrap();
    assert!(empty.extra_ca_certs.is_none());
    group_host::trust(&empty).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str, text: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    };
    let ca = file("ca.pem", CA);
    let c = config(&[("EXTRA_CA_CERTS", &ca), ("PRIVATE_ADDRESSES", "on")]).unwrap();
    assert!(c.extra_ca_certs == Some(ca.into()) && c.private_addresses);
    // Only a file of certificates, each one whole.
    let broken = file("broken.pem", &CA.replace("MIIB", "MIIC"));
    for path in [file("none.pem", "none"), broken, "/nowhere.pem".into()] {
        let refused = group_host::trust(&config(&[("EXTRA_CA_CERTS", &path)]).unwrap());
        let said = format!("EXTRA_CA_CERTS is no PEM file of certificates: {path}");
        assert_eq!(refused.unwrap_err().to_string(), said);
    }
    let refused = config(&[("PRIVATE_ADDRESSES", "yes")]).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "PRIVATE_ADDRESSES is on or off, not yes"
    );
}

/// A server of that network's: its certificate, from [`CA`], for
/// localhost and 127.0.0.1, and its key.
const SERVER: &str = "-----BEGIN CERTIFICATE-----
MIIByDCCAW6gAwIBAgIUdofo4Z7sNZkpLMmn+sI3Pr8JOYMwCgYIKoZIzj0EAwIw
HTEbMBkGA1UEAwwSZ3JvdXAgaG9zdCB0ZXN0IENBMCAXDTI2MTEyNjE3MjI0M1oY
DzIxMjYxMTAyMTcyMjQzWjAUMRIwEAYDVQQDDAlsb2NhbGhvc3QwWTATBgcqhkjO
PQIBBggqhkjOPQMBBwNCAASBv6dwACMuW+v/bqdKUN8+yZkTlvTxdc/VDfF93C/N
o1zxo8HFs4YBCoqYJmq+DiUO1qAl4veGsvpMYkDgFkP3o4GSMIGPMAwGA1UdEwEB
/wQCMAAwDgYDVR0PAQH/BAQDAgeAMBMGA1UdJQQMMAoGCCsGAQUFBwMBMBoGA1Ud
EQQTMBGCCWxvY2FsaG9zdIcEfwAAATAdBgNVHQ4EFgQUQKgH9m6MR/qmpVTBEMav
FT6nPrQwHwYDVR0jBBgwFoAU2pmOFkgvIjUxjoVPYESohoNkdo8wCgYIKoZIzj0E
AwIDSAAwRQIhANYQxrmU7QIaj1hvNfS6LdOeDzhudxrlTu01tstYA9yiAiA1XPbV
SwXZF7eYoggjOPWKTHXVyLU6su3Bads+MJa97Q==
-----END CERTIFICATE-----
";
const SERVER_KEY: &str = "-----BEGIN PRIVATE KEY-----
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgSFYbujBF+1R0sKA1
PnylPgD34Lkp2x7oHvTbsDJzYeuhRANCAASBv6dwACMuW+v/bqdKUN8+yZkTlvTx
dc/VDfF93C/No1zxo8HFs4YBCoqYJmq+DiUO1qAl4veGsvpMYkDgFkP3
-----END PRIVATE KEY-----
";

#[tokio::test]
async fn its_clients_trust_the_certificate_authority_named() {
    // A server of the test network on https: harness/tls-proxy.mjs with a
    // certificate from its authority, in front of one on http.
    let plain = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let target = plain.local_addr().unwrap().port().to_string();
    let app = axum::Router::new().route("/", axum::routing::get(|| async { "here" }));
    tokio::spawn(async { axum::serve(plain, app).await });
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str, text: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut front = Command::new("node")
        .arg(root.join("harness/tls-proxy.mjs"))
        .args([file("cert.pem", SERVER), file("key.pem", SERVER_KEY)])
        .arg(target)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("node runs harness/tls-proxy.mjs");
    let mut port = String::new();
    let out = front.stdout.take().unwrap();
    BufReader::new(out).read_line(&mut port).unwrap();
    let url = format!("https://127.0.0.1:{}/", port.trim());

    // With the public authorities alone, its certificate is refused.
    let refused = group_host::client().get(&url).send().await.unwrap_err();
    let refused = format!("{refused:?}");
    assert!(refused.contains("UnknownIssuer"), "{refused}");
    // Its own named as well, every client built from then on trusts it.
    let c = config(&[("EXTRA_CA_CERTS", &file("ca.pem", CA))]).unwrap();
    group_host::trust(&c).unwrap();
    let answer = group_host::client().get(&url).send().await.unwrap();
    assert_eq!(answer.text().await.unwrap(), "here");
    // Its stdin closed, the front stops.
    drop(front.stdin.take());
    front.wait().unwrap();
}
