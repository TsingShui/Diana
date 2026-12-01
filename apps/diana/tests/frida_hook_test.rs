use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::Value;

fn fixture(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../quality/fixtures")
        .join(path)
        .join("classes.dex")
}

fn hook(path: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_diana"))
        .arg("frida-hook")
        .arg(fixture(path))
        .args(args)
        .output()
        .expect("run diana frida-hook")
}

fn agent(output: Output) -> (String, Value) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let script = String::from_utf8(output.stdout).unwrap();
    assert!(script.starts_with("import Java from 'frida-java-bridge';"));
    assert!(script.contains("globalThis.installDianaHooks = function (loader)"));
    let source = script
        .lines()
        .find_map(|line| line.strip_prefix("const plan = ")?.strip_suffix(';'))
        .expect("agent contains a serialized plan");
    let plan = serde_json::from_str(source).unwrap();
    (script, plan)
}

#[test]
fn class_lists_original_candidates_and_exclusions() {
    let output = hook(
        "classes/class-bridge",
        &["fixture.ClassBridge$Box", "--list"],
    );
    assert!(output.status.success());
    let table = String::from_utf8(output.stdout).unwrap();
    assert!(table.starts_with("at\tkind\tstatus\tmethod\n"));
    assert!(table.contains(
        "e0:l0:c0:m2\tinstance\tcandidate\tLfixture/ClassBridge$Box;->compare(Ljava/lang/Comparable;Ljava/lang/Comparable;)I"
    ));
    assert!(table.contains("e0:l0:c0:m3\tinstance\tbridge method\t"));
    assert!(table.contains("e0:l0:c0:m0\tinstance\tconstructor or class initializer\t"));
}

#[test]
fn generation_preserves_array_types_and_selection_order() {
    let (_, plan) = agent(hook(
        "atoms/array-basic",
        &[
            "e0:l0:c0:m5",
            "Lfixture/ArrayBasic;->write([III)V",
            "e0:l0:c0:m5",
        ],
    ));
    assert_eq!(
        plan,
        serde_json::json!({
            "className": "fixture.ArrayBasic",
            "methods": [
                {
                    "at": "e0:l0:c0:m5",
                    "signature": "Lfixture/ArrayBasic;->nested([[III)I",
                    "name": "nested",
                    "parameterTypes": ["[[I", "int", "int"],
                    "isStatic": true,
                },
                {
                    "at": "e0:l0:c0:m8",
                    "signature": "Lfixture/ArrayBasic;->write([III)V",
                    "name": "write",
                    "parameterTypes": ["[I", "int", "int"],
                    "isStatic": true,
                }
            ],
        })
    );
}

#[test]
fn nested_owner_and_reference_parameter_keep_binary_names() {
    let (_, virtual_call) = agent(hook(
        "atoms/invoke-basic",
        &["Lfixture/InvokeBasic;->virtualCall(Lfixture/InvokeBasic$Step;)I"],
    ));
    assert_eq!(
        virtual_call["methods"][0]["parameterTypes"],
        serde_json::json!(["fixture.InvokeBasic$Step"])
    );

    let (_, next) = agent(hook("atoms/invoke-basic", &["e0:l0:c1:m2"]));
    assert_eq!(next["className"], "fixture.InvokeBasic$Step");
    assert_eq!(next["methods"][0]["parameterTypes"], serde_json::json!([]));
    assert_eq!(next["methods"][0]["isStatic"], false);
}

#[test]
fn invalid_selection_leaves_existing_output_intact() {
    let directory = tempfile::tempdir().unwrap();
    let target = directory.path().join("hook.js");
    std::fs::write(&target, "existing").unwrap();
    let output = hook(
        "atoms/invoke-basic",
        &["e0:l0:c2:m8", "e0:l0:c1:m2", "-o", target.to_str().unwrap()],
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("one original class"));
    assert_eq!(std::fs::read_to_string(target).unwrap(), "existing");

    let output = hook("classes/class-bridge", &["e0:l0:c0:m3"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("bridge method"));
}
