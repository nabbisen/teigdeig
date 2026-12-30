use std::collections::BTreeMap;

use super::{
    ActiveRelease, ContentType, DocumentPath, DocumentRef, FormatError, HostBinding, Manifest,
    PathError, SitePointer, keys,
};
use crate::digest::Sha256;
use crate::hostname::Hostname;
use crate::id::{ReleaseId, SiteId, TenantId};
use crate::time::Timestamp;

fn at(millis: i64) -> Timestamp {
    Timestamp::from_millis(millis).expect("in range")
}

fn tenant() -> TenantId {
    TenantId::from_parts(at(1), 1)
}

fn site() -> SiteId {
    SiteId::from_parts(at(2), 2)
}

fn release() -> ReleaseId {
    ReleaseId::from_parts(at(3), 3)
}

fn manifest() -> Manifest {
    let mut documents = BTreeMap::new();
    for path in [
        "/content/v0/index.json",
        "/content/v0/entries/article/hello.json",
    ] {
        documents.insert(
            DocumentPath::parse(path).expect("a path"),
            DocumentRef {
                sha256: Sha256::of(path.as_bytes()),
                bytes: 12,
                content_type: ContentType::Json,
            },
        );
    }
    Manifest::new(tenant(), site(), release(), at(4), documents)
}

#[test]
fn a_path_names_a_document_and_nothing_else() {
    for good in [
        "/index.json",
        "/content/v0/entries/article/hello-world.json",
        "/a/b_c/d.e",
    ] {
        assert_eq!(DocumentPath::parse(good).expect("a path").as_str(), good);
    }
    assert_eq!(DocumentPath::parse(""), Err(PathError::NotAbsolute));
    assert_eq!(DocumentPath::parse("/"), Err(PathError::NotAbsolute));
    assert_eq!(
        DocumentPath::parse("index.json"),
        Err(PathError::NotAbsolute)
    );
    assert_eq!(DocumentPath::parse("//index.json"), Err(PathError::Segment));
    assert_eq!(DocumentPath::parse("/a//b"), Err(PathError::Segment));
    assert_eq!(DocumentPath::parse("/a/"), Err(PathError::Segment));
    assert_eq!(DocumentPath::parse("/a/./b"), Err(PathError::Segment));
    assert_eq!(DocumentPath::parse("/a/../b"), Err(PathError::Segment));
    assert_eq!(DocumentPath::parse("/.."), Err(PathError::Segment));
    for bad in [
        "/Index.json",
        "/a b",
        "/a%2fb",
        "/a?b",
        "/a#b",
        "/a\\b",
        "/å",
        "/a\n",
        "/a;b",
    ] {
        assert_eq!(
            DocumentPath::parse(bad),
            Err(PathError::Character),
            "{bad:?}"
        );
    }
    assert!(DocumentPath::parse(&format!("/{}", "a".repeat(511))).is_ok());
    assert_eq!(
        DocumentPath::parse(&format!("/{}", "a".repeat(512))),
        Err(PathError::TooLong)
    );
}

#[test]
fn a_manifest_is_read_back_as_it_was_written() {
    let manifest = manifest();
    let bytes = manifest.to_bytes();
    assert_eq!(Manifest::from_bytes(&bytes), Ok(manifest.clone()));
    // The same manifest gives the same bytes, so its digest identifies it.
    assert_eq!(Sha256::of(&bytes), Sha256::of(&manifest.to_bytes()));
}

#[test]
fn the_bytes_of_a_manifest_are_this_exact_format() {
    let text = String::from_utf8(manifest().to_bytes()).expect("JSON is UTF-8");
    let hello = Sha256::of(b"/content/v0/entries/article/hello.json");
    let index = Sha256::of(b"/content/v0/index.json");
    assert_eq!(
        text,
        format!(
            concat!(
                r#"{{"format":"teigdeig.release-manifest/1","#,
                r#""tenant":"{tenant}","site":"{site}","release":"{release}","#,
                r#""created_at_ms":4,"documents":{{"#,
                r#""/content/v0/entries/article/hello.json":"#,
                r#"{{"sha256":"{hello}","bytes":12,"content_type":"application/json"}},"#,
                r#""/content/v0/index.json":"#,
                r#"{{"sha256":"{index}","bytes":12,"content_type":"application/json"}}}}}}"#
            ),
            tenant = tenant(),
            site = site(),
            release = release(),
            hello = hello,
            index = index,
        )
    );
}

#[test]
fn an_object_of_another_format_or_shape_is_refused() {
    let good = String::from_utf8(manifest().to_bytes()).expect("JSON is UTF-8");

    let newer = good.replace("release-manifest/1", "release-manifest/2");
    assert_eq!(
        Manifest::from_bytes(newer.as_bytes()),
        Err(FormatError::UnknownFormat(
            "teigdeig.release-manifest/2".into()
        ))
    );
    // A pointer is not a manifest, even though both are JSON.
    let pointer = SitePointer::initial(tenant(), site(), at(1)).to_bytes();
    assert!(matches!(
        Manifest::from_bytes(&pointer),
        Err(FormatError::Malformed(_))
    ));

    for broken in [
        good.replace("application/json", "text/html"),
        good.replace("/content/v0/index.json", "/content/v0/../index.json"),
        good.replace("\"bytes\":12", "\"bytes\":-1"),
        good.replace("\"created_at_ms\":4", "\"created_at_ms\":4,\"note\":\"x\""),
        good.replace(&tenant().to_string(), "ten_1"),
        good.replace(&site().to_string(), &tenant().to_string()),
        String::from("{}"),
        String::from("[]"),
        String::new(),
    ] {
        assert!(
            matches!(
                Manifest::from_bytes(broken.as_bytes()),
                Err(FormatError::Malformed(_))
            ),
            "{broken}"
        );
    }
}

#[test]
fn a_pointer_starts_empty_and_counts_its_replacements() {
    let first = SitePointer::initial(tenant(), site(), at(10));
    assert_eq!(first.generation, 0);
    assert_eq!(first.active, None);
    assert_eq!(
        SitePointer::from_bytes(&first.to_bytes()),
        Ok(first.clone())
    );

    let active = ActiveRelease {
        release: release(),
        manifest_sha256: Sha256::of(b"manifest"),
        manifest_bytes: 8,
    };
    let second = first.advanced(active, at(20));
    assert_eq!(second.generation, 1);
    assert_eq!(second.active, Some(active));
    assert_eq!((second.tenant, second.site), (tenant(), site()));
    assert_eq!(second.updated_at_ms, at(20));
    assert_eq!(
        SitePointer::from_bytes(&second.to_bytes()),
        Ok(second.clone())
    );
    assert_eq!(second.advanced(active, at(30)).generation, 2);

    let unknown = String::from_utf8(second.to_bytes())
        .expect("JSON is UTF-8")
        .replace("site-pointer/1", "site-pointer/9");
    assert!(matches!(
        SitePointer::from_bytes(unknown.as_bytes()),
        Err(FormatError::UnknownFormat(_))
    ));
}

#[test]
fn a_host_binding_is_read_back_as_it_was_written() {
    let hostname = Hostname::parse("www.kanelbolle.example").expect("a hostname");
    let binding = HostBinding::new(hostname.clone(), tenant(), site());
    assert_eq!(
        HostBinding::from_bytes(&binding.to_bytes()),
        Ok(binding.clone())
    );
    let text = String::from_utf8(binding.to_bytes()).expect("JSON is UTF-8");
    assert!(
        text.contains(r#""hostname":"www.kanelbolle.example""#),
        "{text}"
    );
    assert_eq!(binding.hostname, hostname);
    // A stored binding has the one spelling of its hostname. Another
    // spelling was not written by this code, and a text that is no hostname
    // is refused as well.
    for other in [
        "WWW.Kanelbolle.Example",
        "www.kanelbolle.example.",
        "www.kanelbolle.example/x",
    ] {
        let changed = text.replace("www.kanelbolle.example", other);
        assert!(
            HostBinding::from_bytes(changed.as_bytes()).is_err(),
            "{other}"
        );
    }
}

#[test]
fn every_key_of_a_tenant_is_under_the_prefix_of_that_tenant() {
    let prefix = format!("v1/tenants/{}/", tenant());
    let digest = Sha256::of(b"document");
    assert_eq!(
        keys::pointer(tenant(), site()),
        format!("{prefix}sites/{}/pointer.json", site())
    );
    assert_eq!(
        keys::manifest(tenant(), site(), release()),
        format!(
            "{prefix}sites/{}/releases/{}/manifest.json",
            site(),
            release()
        )
    );
    assert_eq!(
        keys::blob(tenant(), &digest),
        format!("{prefix}blobs/sha256/{digest}")
    );
    let hostname = Hostname::parse("www.kanelbolle.example").expect("a hostname");
    assert_eq!(
        keys::host(&hostname),
        "v1/hosts/www.kanelbolle.example.json"
    );
}

#[test]
fn no_hostname_can_name_a_key_outside_the_hosts() {
    // Whatever parses as a hostname has no slash, so the key of its binding
    // cannot leave `v1/hosts/`.
    for text in [
        "a/b.example",
        "../tenants/x.example",
        "a.example/../../x",
        "%2e%2e.example",
    ] {
        assert!(Hostname::parse(text).is_err(), "{text}");
    }
}
