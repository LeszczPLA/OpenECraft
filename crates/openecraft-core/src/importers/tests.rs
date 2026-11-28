use super::*;

#[test]
fn the_importers_name_their_files() {
    let all = builtin();
    let epr = all.iter().find(|i| i.name == "epr").unwrap();
    assert!(epr.reads("Haus.EPR") && epr.reads("a.b.epr") && !epr.reads("haus.oec") && !epr.reads("epr"));
    assert!((epr.run)(b"no project").is_err());
}
