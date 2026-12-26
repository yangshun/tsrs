// testdata/regressions/shared-results-reuse: shared.ts has 200 top-level consts whose inferred types are in the
// shared-results category (literal unions, tuples, references to declared classes and interfaces), and eight files
// read all of them. With four checkers, the first checker to finish a type publishes it and the others rebuild it from
// the store (crates/tsrs_checker/src/sharedresults.rs). Each file prints five of the types in errors, so a type rebuilt
// wrongly changes the diagnostics. Which checker finishes a type first depends on timing, so each test retries until a
// run has imported (or, in shadow mode, compared) at least one result.

use std::path::{Path, PathBuf};
use std::process::Command;

const ATTEMPTS: usize = 5;

fn case() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/regressions/shared-results-reuse")
}

/// The diagnostics and the shared-results total named `counter` ("imported", "shadow checks equal", ...).
fn tsrs(shared_results: Option<&str>, counter: &str) -> (String, u64) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tsrs"));
    cmd.current_dir(case()).args(["-p", ".", "--pretty", "false", "--fast", "--checkers", "4"]);
    for var in ["TSRS_FAST", "TSRS_CHECKER_ASSIGNMENT", "TSRS_HISTORY", "TSRS_SHARED_RESULTS"] {
        cmd.env_remove(var);
    }
    if let Some(value) = shared_results {
        cmd.env("TSRS_SHARED_RESULTS", value);
    }
    let out = cmd.env("TSRS_SHARED_RESULTS_STATS", "1").output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    // Shadow mode panics when a rebuilt type differs from the one the checker computed.
    assert_eq!(out.status.code(), Some(2), "TSRS_SHARED_RESULTS={shared_results:?}: {stderr}");
    let total = stderr
        .lines()
        .find_map(|line| line.strip_prefix("tsrs: shared results: "))
        .and_then(|totals| {
            totals.split(", ").find_map(|t| t.strip_suffix(counter)?.strip_suffix(' '))
        })
        .unwrap_or_else(|| panic!("no shared results {counter} total in stderr: {stderr}"))
        .parse()
        .unwrap();
    (String::from_utf8_lossy(&out.stdout).into_owned(), total)
}

fn expected() -> String {
    std::fs::read_to_string(case().join("expected.txt")).unwrap()
}

/// Runs until `counter` is at least 1, checking the diagnostics of every run.
fn assert_reused(shared_results: Option<&str>, counter: &str) {
    let expected = expected();
    let mut seen = 0;
    for _ in 0..ATTEMPTS {
        let (output, total) = tsrs(shared_results, counter);
        assert_eq!(
            output.trim_end(),
            expected.trim_end(),
            "TSRS_SHARED_RESULTS={shared_results:?}"
        );
        seen = total;
        if seen > 0 {
            return;
        }
    }
    panic!(
        "TSRS_SHARED_RESULTS={shared_results:?}: {counter} was {seen} in each of {ATTEMPTS} runs"
    );
}

#[test]
fn imported_results_print_the_same_diagnostics() {
    assert_reused(None, "imported");
}

#[test]
fn shadow_mode_rebuilds_the_computed_types() {
    assert_reused(Some("shadow"), "shadow checks equal");
}

/// Runs `testdata/<case>` with 2 and 4 checkers, once for each of `seeds`, and passes on what it prints, and
/// `expected.txt`. The seed says which checker gets which file. Without one, a checker that has finished a file takes the
/// next one.
fn for_every_run(case: &str, seeds: &[Option<u32>], check: impl Fn(&str, &str)) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata").join(case);
    let expected = std::fs::read_to_string(dir.join("expected.txt")).unwrap();
    for checkers in ["2", "4"] {
        for seed in seeds {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_tsrs"));
            cmd.current_dir(&dir).args(["-p", ".", "--pretty", "false", "--fast"]);
            cmd.args(["--checkers", checkers]).env_remove("TSRS_SHARED_RESULTS");
            if let Some(seed) = seed {
                cmd.args(["--checkerAssignment", &format!("random:{seed}")]);
            }
            check(&String::from_utf8_lossy(&cmd.output().unwrap().stdout), &expected);
        }
    }
}

fn assert_expected_in_every_run(case: &str) {
    for_every_run(case, &[None; 3], |output, expected| {
        assert_eq!(output.trim_end(), expected.trim_end());
    });
}

/// The errors in the files of `testdata/one-order-per-file/<case>` depend on which file is checked first, and that differs
/// between runs. `expected.txt` has a paragraph for each text that tsgo prints for one of the files, in any order of them.
fn assert_errors_of_one_order(case: &str) {
    let seeds: Vec<_> = (1..=8).map(Some).chain([None; 6]).collect();
    for_every_run(&format!("one-order-per-file/{case}"), &seeds, |output, expected| {
        let mut files: Vec<(&str, Vec<&str>)> = Vec::new();
        for line in output.lines() {
            let file = line.split('(').next().unwrap();
            match files.last_mut() {
                Some((last, lines)) if line.starts_with(' ') || *last == file => lines.push(line),
                _ => files.push((file, vec![line])),
            }
        }
        assert!(!files.is_empty(), "no errors");
        for (_, lines) in files {
            let errors = lines.join("\n");
            assert!(expected.trim_end().split("\n\n").any(|known| known == errors), "{errors}");
        }
    });
}

/// A constant is a property name of the interface whose keys its type asks for. While Go completes the members of that
/// interface, the constant's type has the keys found so far. A checker that computes it then must not hand it to the
/// others. From 8 checkers on the output varies without shared results too, so the case is not in testdata/regressions.
#[test]
fn a_type_made_of_half_known_members_is_not_shared() {
    assert_expected_in_every_run("shared-results-unfinished");
}

/// The checker of a file takes nothing from the store for the file's own declarations: what the inference of a return
/// type asks for at a loop has to be asked for before the loop is checked.
#[test]
fn the_checker_of_a_file_infers_its_return_types_itself() {
    assert_expected_in_every_run("regressions/shared-results-loop-order");
}

/// The same for the files that import each other with it: what a declaration in one of them asks for at a loop in another
/// has to be asked for before that loop is checked, so nothing there is taken from the store and no argument left out.
#[test]
fn the_files_of_an_import_circle_are_evaluated_in_order() {
    assert_expected_in_every_run("regressions/type-only-import-circles");
}

/// The type of `saved` after a loop depends on what is asked for first there. The checker of report.ts reports the call that
/// does not accept it, and so does another one that needs the type of `summary`, with another type in the message.
#[test]
fn an_error_with_another_type_is_not_reported_twice() {
    assert_errors_of_one_order("loop-in-two-orders");
}

/// In the `finally` block the walk for `last` comes to the assignment in the `try` block, whose type is unfinished there,
/// and uses it again when it has begun the loop for `last`. What it makes of it depends on the order, so another checker
/// must not get it.
#[test]
fn what_a_loop_keeps_from_an_unfinished_type_is_not_shared() {
    assert_errors_of_one_order("loop-asked-again");
}

/// `size` in scan.ts comes before the loop, and the labels that it refers to lead to it. tsgo prints no error in any order
/// of the files. A checker that has taken the type of the labels for another file must look at what it has left out in
/// them before it checks scan.ts.
#[test]
fn what_leads_to_a_loop_is_asked_for_before_it() {
    let seeds: Vec<_> = (1..=20).map(Some).collect();
    for_every_run("loop-asked-for-early", &seeds, |output, expected| assert_eq!(output, expected));
}

/// tsgo finds the circle at another declaration if it checks another file first. What a checker finds in a file that
/// another one checks is not added to what that one finds.
#[test]
fn a_circle_is_reported_as_one_checker_finds_it() {
    assert_errors_of_one_order("circle-in-two-orders");
}

/// The checker of use.ts finds a circle around the function in widget.ts, and that of widget.ts finds none. So what the first
/// one reports about the function does not belong to the errors of the second one.
#[test]
fn an_error_about_a_function_comes_with_the_others_of_its_order() {
    assert_errors_of_one_order("function-in-two-orders");
}

/// The checker of names.ts makes the instance of `Copy` whose type parameter is circular. That of types.ts does not, but
/// if it finds other errors, that one does not belong to them.
#[test]
fn an_error_about_an_instance_comes_with_the_others_of_its_order() {
    assert_errors_of_one_order("instance-in-two-orders");
}
