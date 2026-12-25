// testdata/regressions/type-only-evaluation: uses.ts asks for the types of the declarations in values.ts, whose
// initializers and bodies have calls with errors in arguments that do not change those types. A checker leaves such
// arguments to the checker of their file (crates/tsrs_checker/src/typeonly.rs), so each error must be there once,
// whichever checker has which file and whatever it checks first.

use std::path::Path;
use std::process::Command;

#[test]
fn every_argument_is_checked_once_by_the_checker_of_its_file() {
    let case = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/regressions/type-only-evaluation");
    let expected = std::fs::read_to_string(case.join("expected.txt")).unwrap();
    for seed in 0..12 {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tsrs"));
        cmd.current_dir(&case).args(["-p", ".", "--pretty", "false", "--fast", "--checkers", "3"]);
        for var in ["TSRS_FAST", "TSRS_HISTORY", "TSRS_TYPE_ONLY", "TSRS_SHARED_RESULTS"] {
            cmd.env_remove(var);
        }
        // Each file on a random checker, and each checker's files in a random order.
        let out = cmd.env("TSRS_CHECKER_ASSIGNMENT", format!("random:{seed}")).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "seed {seed}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim_end(),
            expected.trim_end(),
            "seed {seed}"
        );
    }
}
