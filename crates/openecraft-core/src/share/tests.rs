use super::*;

#[test]
fn base64_goes_there_and_back() {
    for bytes in [&b""[..], b"f", b"fo", b"foo", b"foob", b"fooba", b"foobar", &[0xff, 0xfe, 0x00, 0x80]] {
        let text = encode(bytes);
        assert!(text.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'), "{text}");
        assert_eq!(decode(&text).as_deref(), Some(bytes));
    }
    assert_eq!(encode(b"foobar"), "Zm9vYmFy");
    assert_eq!(encode(b"\xfb\xff"), "-_8");
    assert_eq!(decode("Zm9v!"), None);
}

#[test]
fn a_link_holds_the_project() {
    let prj = (crate::sample::EXAMPLES[1].build)();
    let link = link("https://editor.example.com/app/#wiring", &prj);
    assert!(link.starts_with("https://editor.example.com/app/#project="), "{}", &link[..60]);
    let back = project(code_of(&link).unwrap()).unwrap();
    assert_eq!(back.pages.len(), prj.pages.len());
    assert_eq!(back.to_json(), prj.to_json());
    // A small example fits where addresses are cut: its parts are those of the library.
    assert!(link.len() < LONG, "{} characters", link.len());
    let own = Project { parts: vec![crate::model::Part { number: "OWN-1".into(), ..Default::default() }], ..prj.clone() };
    assert_eq!(project(&code(&own)).unwrap().parts[0].number, "OWN-1", "a part of its own comes whole");
}

#[test]
fn a_bigger_project_comes_back_whole() {
    let prj = crate::sample::demo_project();
    assert_eq!(project(&code(&prj)).unwrap().to_json(), prj.to_json());
}

#[test]
fn the_code_is_found_in_the_address() {
    assert_eq!(code_of("#project=abc"), Some("abc"));
    assert_eq!(code_of("project=abc"), Some("abc"));
    assert_eq!(code_of("https://x/#wiring&project=abc"), Some("abc"));
    assert_eq!(code_of("#wiring"), None);
    assert_eq!(code_of("#project="), None);
    assert_eq!(code_of("#projects=abc"), None);
}

#[test]
fn a_broken_code_is_refused() {
    assert!(project("!!").is_err());
    assert!(project("Zm9vYmFy").is_err(), "not deflated");
    assert!(project(&encode(&miniz_oxide::deflate::compress_to_vec(b"{\"pages\": 3}", 6))).is_err(), "not a project");
}


