use assert_cmd::Command;
use predicates::prelude::*;
use std::{fs, path::PathBuf};

#[test]
fn test_input_full_process_with_expected_output_file() {
    let read_dir = fs::read_dir("./tests/test_cases").expect("Test cases must be there");

    for dir in read_dir {
        let entry = dir.unwrap();

        if !entry.file_type().unwrap().is_dir() {
            continue;
        }

        let mut input_path = entry.path().clone();
        input_path.push("input.csv");

        let mut output_path = entry.path().clone();
        output_path.push("output.csv");

        run_and_compare(input_path, output_path);
    }
}

fn run_and_compare(input: PathBuf, output: PathBuf) {
    println!("running test case pair:");
    println!("\tinput:\t{}", input.as_os_str().display());
    println!("\toutput:\t{}", output.as_os_str().display());

    let output = fs::read_to_string(output).unwrap();
    // panic!("{output}");§
    let mut assert = Command::cargo_bin(assert_cmd::pkg_name!())
        .unwrap()
        .arg(input)
        .assert()
        .success();

    println!("\tasserting lines:");
    for line in output.lines() {
        println!("\t\t- \"{line}\"");
        assert = assert.stdout(predicate::str::contains(line))
    }
}
