// Type ids break ties in the order of a union's constituents and in the recursion cutoff for deeply nested types, so the
// default mode creates exactly the types tsgo creates. Each fixture under testdata/type-count has tsgo's `Types:` line
// with one checker in `types.txt`. `a.ts` says which types the fixture is about.

use std::path::Path;
use std::process::Command;

fn types_line(text: &str) -> String {
    let line = text.lines().find(|l| l.starts_with("Types:")).expect("a Types: line");
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn aliased_intersection_property_creates_the_types_tsgo_does() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/type-count/aliased-intersection-property");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tsrs"));
    cmd.current_dir(&dir).args([
        "-p",
        ".",
        "--pretty",
        "false",
        "--extendedDiagnostics",
        "--singleThreaded",
    ]);
    // The preset, the history, lazy members and the tsrs-only caches all change the count.
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("TSRS_") {
            cmd.env_remove(name);
        }
    }
    let out = cmd.output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    let expected = std::fs::read_to_string(dir.join("types.txt")).unwrap();
    assert_eq!(types_line(&stdout), types_line(&expected));
}
