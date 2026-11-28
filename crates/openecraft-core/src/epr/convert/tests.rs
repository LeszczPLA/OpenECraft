use super::*;
use crate::epr::chunk;
use crate::epr::tests::{chunk as build, record, text, Rec};

#[test]
fn rotation_and_mirroring_are_converted() {
    // The old program turns first and mirrors then; here a symbol is mirrored first.
    for turns in 0..4u8 {
        for (mirror_x, mirror_y) in [(false, false), (true, false), (false, true), (true, true)] {
            let q = p(3.0, 1.0);
            let mut want = q.transform(turns, false);
            if mirror_x {
                want.x = -want.x;
            }
            if mirror_y {
                want.y = -want.y;
            }
            let (rot, mirror) = orientation(turns, mirror_x, mirror_y);
            assert!(q.transform(rot, mirror).same(want), "{turns} {mirror_x} {mirror_y}");
        }
    }
}

#[test]
fn tags_plants_and_names() {
    let sh = Sheet { location: "+W2".into(), ..Default::default() };
    let tag = |tag: &str, counter| tag_of(&Placed { tag: tag.into(), counter, ..Default::default() }, &sh);
    assert_eq!(tag("-F%C", 3), "-F3");
    assert_eq!(tag("-X2.%C+%P", 7), "-X2.7+W2");
    assert_eq!(tag("%SF%R.%C", 2), "-F.2");
    assert_eq!(tag("unbekannt", 0), "-unbekannt");
    assert_eq!(tag("  ", 0), "");
    // Without a location the sign in front of it goes too.
    assert_eq!(tag_of(&Placed { tag: "-E1+%P".into(), ..Default::default() }, &Sheet::default()), "-E1");

    let plant = |name: &str, short: &str| designation(&Plant { name: name.into(), short: short.into(), ..Default::default() });
    assert_eq!(plant("=HV1 Hauptverteilung KG", ""), "HV1");
    assert_eq!(plant("Unterverteilung OG", "UV2"), "UV2");
    assert_eq!(plant("Anlage 1", ""), "Anlage1");
    assert_eq!(plant("UV3 Garage", ""), "UV3");

    assert_eq!((letters("-F%C"), letters("%SQ%R.%C"), letters("-XD12"), letters("%C")), ("F".to_string(), "Q".to_string(), "XD".to_string(), String::new()));
    assert_eq!((slug("Leitungsschutzsch."), slug("Öffner, Taster")), ("leitungsschutzsch".to_string(), "oeffner_taster".to_string()));
    assert_eq!((cross_section(150), cross_section(1000), cross_section(0)), ("1.5 mm²".to_string(), "10 mm²".to_string(), String::new()));
    assert_eq!((class("Relais"), class("Öffner"), class("Motor")), (Class::Coil, Class::Contact(ContactKind::Nc), Class::Other));
}

#[test]
fn the_size_of_a_picture_is_read() {
    let jpeg = [0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xC0, 0, 17, 8, 0, 30, 0, 40, 3, 1, 0x11, 0];
    assert_eq!(jpeg_size(&jpeg), Some([40, 30]));
    assert_eq!(jpeg_size(b"no picture at all"), None);
}

/// A symbol without connection points (`pins` false) or with one at its origin.
fn symbol(id: u64, name: &str, pins: bool) -> Vec<u8> {
    let mut records = record(5, &[(-20, -20), (20, 20)], &[]);
    if pins {
        records.extend(record(7, &[(0, 0), (0, 0)], &[(16, 1)]));
    }
    build("SYM", &Rec::new(116).text(0, name).text(40, "-E%C").id(80, id).0, &[build("GRD", &[0; 8], &[build("GRS", &records, &[])])])
}

fn placed(id: u64, symbol: u64, x: i32, tag: &str) -> Vec<u8> {
    let rec = Rec::new(160).i32(64, x).i32(68, 500).put(76, &1.5f32.to_le_bytes()).id(96, id).id(104, symbol);
    build("VSY", &rec.0, &[text("TIT", tag)])
}

fn project(plants: &[Vec<u8>]) -> File {
    let symbols = [symbol(1, "Leuchte", true), symbol(2, "Lampensymbole", false)];
    let bytes = [b"EP16".to_vec(), build("PRJ", &Rec::new(152).text(0, "Haus").0, &[symbols.to_vec(), plants.to_vec()].concat())].concat();
    File::read(&chunk::read(&bytes).unwrap())
}

fn sheet(kind: u8, number: u8, children: &[Vec<u8>]) -> Vec<u8> {
    build("BLT", &Rec::new(140).text(0, "Blatt").u8(88, kind).u8(93, number).i32(96, 2770).i32(100, 6).0, children)
}

#[test]
fn every_tag_has_one_main_function() {
    // The lamp in the schematic, again in the schematic, its symbol on the floor plan
    // and a symbol without a tag.
    let plan = sheet(3, 1, &[placed(11, 1, 300, "-E1"), placed(12, 1, 600, "-E1"), placed(13, 2, 900, "-E1"), placed(14, 2, 1200, ""), placed(15, 2, 1500, "-E2")]);
    let file = project(&[build("ANL", &Rec::new(204).text(0, "Anlage 1").id(136, 1).i32(176, 8).0, &[plan])]);
    let prj = convert(&file).project;
    let page = &prj.pages[0];
    // One plant without a designation: the pages have no function.
    assert_eq!((page.function.as_str(), page.symbols[0].tag.as_str()), ("", "-E1"));
    let funcs: Vec<Func> = page.symbols.iter().map(|s| prj.symbol(&s.sym).unwrap().func).collect();
    assert_eq!(funcs, [Func::Main { mirror: false }, Func::Auxiliary, Func::Overview, Func::Graphic, Func::Main { mirror: false }]);
    assert!(page.symbols[3].tag.is_empty());
    // Scaled symbols share the definition of their symbol.
    assert_eq!(page.symbols[0].sym, "user:epr_leuchte@1.5");
    assert_eq!(prj.symbols.iter().filter(|s| s.key.starts_with("user:epr_leuchte")).map(|s| s.key.as_str()).collect::<Vec<_>>(), ["user:epr_leuchte", "user:epr_leuchte_function"]);
    assert_eq!(prj.symbol(&page.symbols[0].sym).unwrap().pins.len(), 1);
    // A portrait sheet with paths of its own.
    let frame = crate::frame::of_page(&prj, 0);
    assert_eq!((frame.landscape, frame.columns), (false, 6));
}

#[test]
fn plants_are_functions_and_computed_sheets_are_report_pages() {
    let plant = |name: &str, id: u64, sheets: &[Vec<u8>]| build("ANL", &Rec::new(204).text(0, name).id(136, id).i32(176, 8).0, sheets);
    let sheets = [sheet(0, 1, &[]), sheet(1, 2, &[]), sheet(3, 3, &[]), sheet(3, 3, &[]), sheet(4, 4, &[]), sheet(2, 5, &[]), sheet(6, 6, &[])];
    let file = project(&[plant("=HV Haupt", 1, &sheets), plant("=HV Reserve", 2, &[sheet(3, 1, &[])]), plant("", 3, &[sheet(3, 1, &[])])]);
    let got = convert(&file);
    let pages: Vec<(&str, &str, PageKind)> = got.project.pages.iter().map(|pg| (pg.function.as_str(), pg.name.as_str(), pg.kind)).collect();
    assert_eq!(
        pages,
        [
            ("HV", "1", PageKind::Cover),
            ("HV", "2", PageKind::Report(ReportKind::TableOfContents.into())),
            ("HV", "3", PageKind::Schematic),
            ("HV", "3.2", PageKind::Schematic),
            ("HV", "4", PageKind::Report(ReportKind::TerminalDiagram.into())),
            ("HV", "6", PageKind::Report(ReportKind::BillOfMaterials.into())),
            ("HV_2", "1", PageKind::Schematic),
            ("A3", "1", PageKind::Schematic),
        ]
    );
    assert_eq!(got.left_out.iter().filter(|l| l.contains("Blatt")).count(), 1);
}

#[test]
fn terminals_with_the_same_number_are_levels() {
    let terminal = |id: u64, x: i32, number: i32| build("OBJ", &Rec::new(64).id(0, id).i32(24, x).i32(28, 500).i32(32, 2).i32(36, number).0, &[]);
    // A wire through the first terminal and one that ends on the second from the side.
    let wire = |points: &[(i32, i32)]| {
        let points: Vec<Vec<u8>> = points.iter().map(|q| build("VBP", &Rec::new(8).i32(0, q.0).i32(4, q.1).0, &[])).collect();
        build("VBG", &Rec::new(60).i32(52, 1).0, &points)
    };
    let plan = sheet(3, 1, &[wire(&[(300, 300), (300, 700)]), wire(&[(350, 500), (392, 500)]), terminal(21, 300, 1), terminal(22, 400, 1), terminal(23, 500, 2)]);
    let strip = build("KLM", &Rec::new(80).i32(52, 2).0, &[text("TIT", "-X7")]);
    let file = project(&[build("ANL", &Rec::new(204).text(0, "Anlage 1").id(136, 1).i32(176, 8).0, &[strip, plan])]);
    let got = convert(&file);
    let (prj, page) = (&got.project, &got.project.pages[0]);
    let labels: Vec<(&str, &str, u8)> = page.symbols.iter().map(|s| (s.tag.as_str(), s.label.as_str(), s.rot)).collect();
    assert_eq!(labels, [("-X7", "1", 0), ("-X7", "1.2", 1), ("-X7", "2", 0)]);
    assert_eq!(prj.strips["-X7"].levels.get("1.2"), Some(&2));
    assert!(got.left_out.iter().any(|l| l.contains("levels")));
    // The wire through the first terminal ends on both of its sides.
    let ends = |q: P| page.wires.iter().filter(|w| w.a.same(q) || w.b.same(q)).count();
    assert_eq!((ends(p(30.0, 49.2)), ends(p(30.0, 50.8)), ends(p(30.0, 50.0))), (1, 1, 0));
    // The second lies in its wire, which ends on its circle.
    assert_eq!(ends(p(39.2, 50.0)), 1);
    assert!(page.values["page.explicit_wire_junctions"] == "true");
}
