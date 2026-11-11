use std::fs;

#[test]
fn built_skill_tracks_source_bytes_and_generator() {
    let root = std::env::temp_dir().join(format!("adr2skill-source-{}", std::process::id()));
    let adrs = root.join("adr");
    let out = root.join("skills");
    fs::create_dir_all(&adrs).unwrap();
    let text = "# JSON\n\n## Decision\n\nUse JSON.\n";
    fs::write(adrs.join("0001-json.md"), text).unwrap();
    adr2skill::build_dir(&adrs, &out, None).unwrap();
    let path = out.join("json/SKILL.md");
    let first = fs::read_to_string(&path).unwrap();
    assert!(
        first.contains("  adr2skill-source: \"0001-json.md\"\n"),
        "{first}"
    );
    let hash = text.bytes().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    });
    assert!(first.contains(&format!(
        "  adr2skill-source-hash: \"fnv1a64:{hash:016x}\"\n"
    )));
    assert!(first.contains(&format!(
        "  adr2skill-generator: \"{}\"\n",
        env!("CARGO_PKG_VERSION")
    )));
    fs::write(adrs.join("0001-json.md"), format!("{text}\n")).unwrap();
    adr2skill::build_dir(&adrs, &out, None).unwrap();
    assert_ne!(first, fs::read_to_string(path).unwrap());
    fs::remove_dir_all(root).unwrap();
}
