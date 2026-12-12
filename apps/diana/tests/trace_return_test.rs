use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../quality/fixtures")
        .join(name)
        .join("classes.dex")
}

fn archive(path: &Path, first: &Path, second: &Path) {
    let script = r#"
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], 'w', compression=zipfile.ZIP_DEFLATED) as archive:
    archive.write(sys.argv[2], 'classes.dex')
    archive.write(sys.argv[3], 'classes2.dex')
"#;
    let status = Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args(["-c", script])
        .arg(path)
        .arg(first)
        .arg(second)
        .status()
        .unwrap();
    assert!(status.success());
}

fn trace(path: &Path, selector: &str, args: &[&str]) -> Vec<Value> {
    query("trace-return", path, selector, args)
}

fn arguments(path: &Path, selector: &str, args: &[&str]) -> Vec<Value> {
    query("trace-argument", path, selector, args)
}

fn query(command: &str, path: &Path, selector: &str, args: &[&str]) -> Vec<Value> {
    let output = Command::new(env!("CARGO_BIN_EXE_diana"))
        .arg(command)
        .arg(path)
        .arg(selector)
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let doc: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(doc["command"], command);
    assert_eq!(
        doc["conditions"].as_bool().unwrap_or(false),
        args.contains(&"--conditions")
    );
    if args.contains(&"--list") {
        assert_eq!(doc["list"], true);
    } else if command == "trace-argument" {
        assert_eq!(
            doc["selection"]["argument"].is_null(),
            args.contains(&"--receiver")
        );
        assert_eq!(doc["selection"]["pc"].is_number(), args.contains(&"--pc"));
        assert_eq!(
            doc["selection"]["callee"].is_string(),
            args.contains(&"--callee")
        );
    }
    assert_eq!(doc["issues"], serde_json::json!([]));
    let nodes = doc["nodes"].as_array().unwrap();
    for (id, node) in nodes.iter().enumerate() {
        if id != 0 {
            assert!(node["parent"].as_u64().unwrap() < id as u64);
        }
        let frame = node["frame"].as_u64().unwrap() as usize;
        assert_eq!(nodes[frame]["kind"], "method");
        assert!(nodes[frame]["at"].is_string());
        if node["kind"] == "link" || !node["link"].is_null() {
            assert!(node["link"].as_u64().unwrap() < id as u64);
        }
    }
    nodes.clone()
}

fn labels<'a>(nodes: &'a [Value], kind: &str) -> Vec<&'a str> {
    nodes
        .iter()
        .filter(|n| n["kind"] == kind)
        .map(|n| n["text"].as_str().unwrap())
        .collect()
}

#[test]
fn repeated_arguments_share_a_value_but_separate_calls_have_distinct_frames() {
    let path = fixture("atoms/value-occurrence-effects");
    let nodes = trace(
        &path,
        "Lfixture/ValueOccurrenceEffects;->combined(II)I",
        &[],
    );
    // tick(pair(adjusted, adjusted)), where adjusted = (tick(x) + y) * 3.
    let calls: Vec<_> = nodes
        .iter()
        .filter(|n| n["kind"] == "call")
        .map(|n| n["pc"].as_u64().unwrap())
        .collect();
    assert_eq!(calls, [16, 11, 0]);
    assert_eq!(
        labels(&nodes, "method")
            .iter()
            .filter(|s| s.ends_with("->tick(I)I"))
            .count(),
        2
    );
    assert_eq!(labels(&nodes, "literal"), ["7", "10", "3", "7"]);
    let link = nodes.iter().find(|n| n["kind"] == "link").unwrap();
    let original = &nodes[link["link"].as_u64().unwrap() as usize];
    assert_eq!(original["pc"], 10);
    assert_eq!(original["frame"], 0);
    assert_eq!(
        nodes[link["parent"].as_u64().unwrap() as usize]["text"],
        "parameter[0]"
    );
    assert_eq!(
        nodes[original["parent"].as_u64().unwrap() as usize]["text"],
        "parameter[1]"
    );
}

#[test]
fn ignored_arguments_are_absent_from_a_resolved_return_slice() {
    let path = fixture("generics/nested-call-inference");
    let nodes = trace(&path, "e0:l0:c0:m7", &[]);
    // keepAfter(flag ? bounded(typed) : bounded(raw), id(typed)) returns only typed.
    assert_eq!(labels(&nodes, "method").len(), 3);
    assert!(
        labels(&nodes, "call")
            .iter()
            .all(|s| !s.contains("bounded"))
    );
    let params: Vec<_> = nodes
        .iter()
        .filter(|n| n["frame"] == 0 && n["kind"] == "parameter")
        .collect();
    assert_eq!(params.len(), 1);
    assert_eq!(params[0]["text"], "parameter[1]");
}

#[test]
fn recursive_calls_and_depth_cutoffs_keep_their_inputs_as_context() {
    let path = fixture("composite/complex-recursion");
    let nodes = trace(&path, "e0:l0:c0:m3", &[]);
    assert_eq!(labels(&nodes, "method").len(), 2);
    assert_eq!(labels(&nodes, "boundary"), ["recursive call"]);
    assert_eq!(labels(&nodes, "input"), ["argument[0]"]);
    let local = trace(&path, "e0:l0:c0:m3", &["--call-depth", "0"]);
    assert_eq!(labels(&local, "method").len(), 1);
    assert_eq!(labels(&local, "boundary"), ["call depth limit"]);
}

#[test]
fn loop_carried_values_link_back_to_the_merge() {
    let nodes = trace(&fixture("branches/predicate-word-join"), "e0:l0:c0:m2", &[]);
    assert_eq!(labels(&nodes, "literal"), ["1"]);
    assert!(
        nodes.iter().any(|n| n["kind"] == "link"
            && nodes[n["link"].as_u64().unwrap() as usize]["kind"] == "merge")
    );
}

#[test]
fn native_and_polymorphic_inputs_keep_wide_argument_ordinals() {
    let nodes = trace(&fixture("atoms/invoke-word-order"), "e0:l0:c0:m1", &[]);
    let boundaries = labels(&nodes, "boundary");
    assert!(boundaries.contains(&"declaration without DEX code"));
    assert!(boundaries.contains(&"dynamic or unsupported dispatch"));
    let mut args = labels(&nodes, "parameter");
    args.sort();
    assert_eq!(
        args,
        [
            "parameter[0]",
            "parameter[1]",
            "parameter[2]",
            "parameter[3]"
        ]
    );
    assert!(!labels(&nodes, "input").contains(&"argument[3]"));
}

#[test]
fn duplicate_dex_owners_never_expand_the_first_hit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("duplicate.apk");
    let dex = fixture("atoms/value-occurrence-effects");
    archive(&path, &dex, &dex);
    let nodes = trace(&path, "e1:l0:c0:m0", &[]);
    assert_eq!(nodes[0]["at"], "e1:l0:c0:m0");
    assert_eq!(labels(&nodes, "method").len(), 1);
    assert!(labels(&nodes, "boundary").contains(&"ambiguous or unrepresentable class location"));
}

#[test]
fn protected_returns_are_published_in_both_formats() {
    let path = fixture("atoms/value-occurrence-effects");
    let nodes = trace(&path, "e0:l0:c0:m2", &[]);
    let returns: Vec<_> = nodes
        .iter()
        .filter(|n| n["kind"] == "return" && n["frame"] == 0)
        .map(|n| n["pc"].as_u64().unwrap())
        .collect();
    assert_eq!(returns, [10, 12]);
    let output = Command::new(env!("CARGO_BIN_EXE_diana"))
        .arg("trace-return")
        .arg(path)
        .arg("e0:l0:c0:m2")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    for (id, node) in nodes.iter().enumerate() {
        let line = text
            .lines()
            .find(|line| {
                line.split_once('#')
                    .is_some_and(|(_, rest)| rest.starts_with(&format!("{id} ")))
            })
            .unwrap();
        assert!(line.contains(node["text"].as_str().unwrap()));
    }
}

#[test]
fn external_call_context_follows_a_helper_in_another_class() {
    let path = fixture("comparison/cross-owner-helper-move/after");
    let nodes = trace(&path, "Lyy/g;->read(I)I", &[]);
    assert_eq!(
        labels(&nodes, "method"),
        ["Lyy/g;->read(I)I", "Lyy/h;->n(I)I"]
    );
    assert_eq!(labels(&nodes, "boundary"), ["owner outside indexed input"]);
    assert_eq!(labels(&nodes, "input"), ["argument[0]"]);
    assert_eq!(labels(&nodes, "literal"), ["-1", "5", "19"]);
    assert!(
        nodes
            .iter()
            .any(|n| n["frame"] == 0 && n["text"] == "parameter[0]")
    );
}

#[test]
fn output_file_and_rejected_depth_preserve_publication_contract() {
    let dir = tempfile::tempdir().unwrap();
    let report = dir.path().join("trace.json");
    let path = fixture("atoms/value-occurrence-effects");
    for (depth, code) in [("0", 0), ("9", 2)] {
        let result = Command::new(env!("CARGO_BIN_EXE_diana"))
            .arg("trace-return")
            .arg(&path)
            .args([
                "e0:l0:c0:m3",
                "--call-depth",
                depth,
                "--format",
                "json",
                "-o",
            ])
            .arg(&report)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(code));
        assert!(result.stdout.is_empty());
        let doc: Value = serde_json::from_slice(&std::fs::read(&report).unwrap()).unwrap();
        assert_eq!(doc["nodes"][1]["text"], "void");
        assert_eq!(doc["call_depth"], 0);
    }
}

fn pcs(nodes: &[Value], kind: &str) -> Vec<u64> {
    nodes
        .iter()
        .filter(|n| n["kind"] == kind)
        .map(|n| n["pc"].as_u64().unwrap())
        .collect()
}

#[test]
fn call_directory_and_logical_inputs_distinguish_overloads_and_wide_values() {
    let path = fixture("atoms/invoke-word-order");
    let caller = "e0:l0:c0:m1";
    let sites = arguments(&path, caller, &["--list"]);
    assert_eq!(pcs(&sites, "site"), [0, 4, 10, 19]);
    assert_eq!(
        sites[2]["layout"],
        serde_json::json!({"receiver":false, "arguments":3})
    );
    assert_eq!(
        sites[3]["layout"],
        serde_json::json!({"receiver":true, "arguments":1})
    );
    for (ord, param) in [
        ("0", "parameter[0]"),
        ("1", "parameter[1]"),
        ("2", "parameter[2]"),
    ] {
        let nodes = arguments(
            &path,
            caller,
            &[
                "--callee",
                "Lfixture/WordOrder;->take(DJI)I",
                "--argument",
                ord,
            ],
        );
        assert_eq!(pcs(&nodes, "site"), [4]);
        assert_eq!(labels(&nodes, "parameter"), [param]);
    }
    let receiver = arguments(&path, caller, &["--pc", "0xa", "--receiver"]);
    assert_eq!(labels(&receiver, "parameter"), ["parameter[3]"]);
    let wide = arguments(&path, caller, &["--pc", "10", "--argument", "0"]);
    assert_eq!(labels(&wide, "parameter"), ["parameter[1]"]);
}

#[test]
fn custom_prototype_has_no_receiver_and_its_bootstrap_is_not_the_callee() {
    let path = fixture("composite/concat-capture-recipes");
    let caller = "Lfixture/ConcatCapture;->numeric(IICZJ)Ljava/lang/String;";
    let wide = arguments(&path, caller, &["--pc", "0", "--argument", "4"]);
    assert_eq!(labels(&wide, "parameter"), ["parameter[4]"]);
    assert_eq!(
        wide[1]["layout"],
        serde_json::json!({"receiver":false, "arguments":5})
    );
    assert!(labels(&wide, "site")[0].contains("bootstrap"));
    let result = Command::new(env!("CARGO_BIN_EXE_diana"))
        .arg("trace-argument")
        .arg(path)
        .args([
            caller,
            "--callee",
            "Ljava/lang/invoke/StringConcatFactory;->makeConcat(IICZJ)Ljava/lang/String;",
            "--argument",
            "0",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains("no matching reachable")
    );
}

#[test]
fn void_invoke_sources_do_not_leak_the_independent_returned_array() {
    let path = fixture("atoms/value-occurrence-effects");
    let caller = "Lfixture/ValueOccurrenceEffects;->twoArrays()[B";
    let nodes = arguments(
        &path,
        caller,
        &[
            "--callee",
            "Lfixture/ValueOccurrenceEffects;->sink([B)V",
            "--argument",
            "0",
        ],
    );
    assert_eq!(pcs(&nodes, "site"), [7]);
    assert_eq!(pcs(&nodes, "value"), [6, 1, 0]);
    assert!(labels(&nodes, "return").is_empty());
    let result = Command::new(env!("CARGO_BIN_EXE_diana"))
        .arg("trace-argument")
        .arg(path)
        .args([caller, "--pc", "0x7", "--argument", "0"])
        .output()
        .unwrap();
    assert!(result.status.success());
    let text = String::from_utf8(result.stdout).unwrap();
    for node in &nodes {
        assert!(text.contains(node["text"].as_str().unwrap()));
    }
}

#[test]
fn calls_inside_a_constructor_keep_their_original_offsets_and_registers() {
    let path = fixture("atoms/joint-expression-cover");
    let caller = "Lfixture/JointCover;->constructed(I)Lfixture/CoverBox;";
    let nested = arguments(
        &path,
        caller,
        &[
            "--callee",
            "Lfixture/JointCover;->take(I)I",
            "--argument",
            "0",
        ],
    );
    assert_eq!(pcs(&nested, "site"), [2, 8]);
    assert_eq!(labels(&nested, "literal"), ["1"]);
    let constructed = arguments(&path, caller, &["--pc", "0xc", "--argument", "1"]);
    assert_eq!(pcs(&constructed, "call"), [8]);
    assert_eq!(labels(&constructed, "literal"), ["1"]);
    let receiver = arguments(&path, caller, &["--pc", "0xc", "--receiver"]);
    assert_eq!(pcs(&receiver, "allocation"), [0]);
    assert!(labels(&receiver, "initialization").is_empty());
    let returned = trace(&path, caller, &["--conditions"]);
    assert_eq!(pcs(&returned, "allocation"), [0]);
    assert_eq!(pcs(&returned, "initialization"), [12]);
    assert_eq!(pcs(&returned, "call"), [2, 8]);
    assert_eq!(labels(&returned, "literal"), ["1"]);
}

#[test]
fn each_input_to_a_join_keeps_its_branch_and_only_one_adds_three() {
    let path = fixture("branches/guard-prefix");
    let caller = "LGuardPrefix;->evaluate(II)I";
    let nodes = arguments(
        &path,
        caller,
        &[
            "--callee",
            "LGuardPrefix;->mark(II)I",
            "--argument",
            "1",
            "--conditions",
        ],
    );
    assert_eq!(pcs(&nodes, "site"), [1, 10, 15]);
    assert_eq!(pcs(&nodes, "condition"), [5, 5]);
    assert_eq!(pcs(&nodes, "call"), [1]);
    let lanes: Vec<_> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n["kind"] == "incoming")
        .collect();
    assert_eq!(lanes.len(), 2);
    for (id, lane) in lanes {
        let merge = &nodes[lane["parent"].as_u64().unwrap() as usize];
        assert_eq!(merge["kind"], "merge");
        assert_eq!(nodes[merge["parent"].as_u64().unwrap() as usize]["pc"], 15);
        let mut children = nodes.iter().filter(|n| n["parent"] == id);
        let value = children.next().unwrap();
        let guard = children.next().unwrap();
        assert_eq!(guard["edge"]["to"], lane["edge"]["from"]);
        if value["pc"] == 7 {
            assert_eq!(guard["edge"]["kind"], "false");
            assert!(guard["text"].as_str().unwrap().contains(" <= "));
        } else {
            assert_eq!(
                nodes[value["link"].as_u64().unwrap() as usize]["text"],
                "parameter[1]"
            );
            assert_eq!(guard["edge"]["kind"], "true");
            assert!(guard["text"].as_str().unwrap().contains(" > "));
        }
    }
    let plain = arguments(&path, caller, &["--pc", "15", "--argument", "1"]);
    assert!(labels(&plain, "call").is_empty());
    assert_eq!(labels(&plain, "literal"), ["3"]);
}

#[test]
fn switch_and_exception_edges_are_not_interpreted_as_boolean_tests() {
    let nodes = arguments(
        &fixture("branches/word-lifetimes"),
        "LWordLifetimes;->swap(II)I",
        &[
            "--callee",
            "LWordLifetimes;->mark(II)I",
            "--argument",
            "1",
            "--conditions",
        ],
    );
    let switch: Vec<_> = nodes
        .iter()
        .filter(|n| n["kind"] == "condition" && n["pc"] == 2)
        .collect();
    assert_eq!(switch.len(), 3);
    assert!(
        switch
            .iter()
            .any(|n| n["edge"]["kind"] == "default" && n["edge"].get("case").is_none())
    );
    for case in [0, 1] {
        assert!(
            switch
                .iter()
                .any(|n| n["edge"]["kind"] == "case" && n["edge"]["case"] == case)
        );
    }
    let nodes = trace(
        &fixture("atoms/value-occurrence-effects"),
        "e0:l0:c0:m2",
        &["--conditions"],
    );
    let exception = nodes
        .iter()
        .find(|n| n["edge"]["kind"] == "exception")
        .unwrap();
    assert!(exception["pc"].is_null());
    assert_eq!(
        nodes[exception["parent"].as_u64().unwrap() as usize]["pc"],
        12
    );
    assert!(
        nodes
            .iter()
            .any(|n| n["kind"] == "condition" && n["frame"] != 0 && n["pc"] == 8)
    );
}

#[test]
fn malformed_queries_are_usage_errors_and_missing_evidence_is_published() {
    let path = fixture("atoms/invoke-word-order");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_diana"))
            .arg("trace-argument")
            .arg(&path)
            .args(["e0:l0:c0:m1", "--format", "json"])
            .args(args)
            .output()
            .unwrap()
    };
    for args in [
        &[][..],
        &["--pc", "4"],
        &["--receiver"],
        &["--list", "--receiver"],
        &["--pc", "0xfffffffff", "--argument", "0"],
        &["--callee", "take", "--receiver"],
        &["--callee", "Lx;->f()V", "--pc", "0", "--receiver"],
        &["--pc", "0", "--receiver", "--argument", "1"],
    ] {
        let result = run(args);
        assert_eq!(result.status.code(), Some(2), "{args:?}");
        assert!(result.stdout.is_empty());
    }
    for (args, message) in [
        (&["--pc", "4", "--receiver"][..], "has no receiver"),
        (&["--pc", "0", "--argument", "2"], "outside 2 declared"),
        (&["--pc", "3", "--argument", "0"], "no matching reachable"),
    ] {
        let result = run(args);
        assert_eq!(result.status.code(), Some(1));
        let doc: Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(doc["nodes"][0]["at"], "e0:l0:c0:m1");
        assert!(doc["issues"][0].as_str().unwrap().contains(message));
    }
}

#[test]
fn a_branch_can_choose_the_constructor_of_an_already_allocated_object() {
    let path = fixture("exceptions/branched-constructor-values");
    let caller = "Lfixture/BranchedConstructorValues;->run(ZZ)I";
    let nodes = trace(&path, caller, &["--conditions"]);
    assert_eq!(pcs(&nodes, "allocation"), [0, 13]);
    assert_eq!(pcs(&nodes, "initialization"), [5, 10, 18, 23]);
    for (id, node) in nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node["kind"] == "initialization")
    {
        let object = &nodes[node["parent"].as_u64().unwrap() as usize];
        let test = nodes
            .iter()
            .find(|n| n["parent"] == id && n["kind"] == "condition")
            .unwrap();
        assert_eq!(test["pc"], if object["pc"] == 0 { 3 } else { 16 });
    }
    let before = arguments(&path, caller, &["--pc", "5", "--receiver"]);
    assert_eq!(pcs(&before, "allocation"), [0]);
    assert!(labels(&before, "initialization").is_empty());
}

#[test]
fn an_argument_crosses_dex_entries_and_control_dependencies_are_opt_in() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sample.apk");
    let caller = fixture("composite/argument-flow/caller");
    let helper = fixture("composite/argument-flow/helper");
    archive(&path, &caller, &helper);
    let reference = "Lfixture/Display;->render(IJII)V";
    let from_caller = |nodes: &[Value]| {
        let mut formals = nodes
            .iter()
            .filter(|n| n["kind"] == "parameter" && n["frame"] == 0)
            .map(|n| n["text"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        formals.sort();
        formals
    };
    let plain = arguments(&path, reference, &["--pc", "4", "--argument", "0"]);
    assert_eq!(from_caller(&plain), ["parameter[2]", "parameter[3]"]);
    let guarded = arguments(
        &path,
        reference,
        &[
            "--callee",
            "Lfixture/Display;->publish(IJ)V",
            "--argument",
            "0",
            "--conditions",
        ],
    );
    assert_eq!(
        from_caller(&guarded),
        ["parameter[0]", "parameter[2]", "parameter[3]"]
    );
    let entries = guarded
        .iter()
        .filter_map(|n| n["at"].as_str())
        .collect::<Vec<_>>();
    assert_eq!(entries, ["e0:l0:c0:m1", "e1:l0:c0:m0"]);
    assert_eq!(pcs(&guarded, "return"), [4, 5]);
    assert_eq!(pcs(&guarded, "condition"), [0, 0]);
    for node in guarded.iter().filter(|n| n["kind"] == "condition") {
        let ret = &guarded[node["parent"].as_u64().unwrap() as usize];
        assert_eq!(ret["frame"], node["frame"]);
        assert_eq!(
            node["edge"]["kind"],
            if ret["pc"] == 4 { "false" } else { "true" }
        );
    }
    let wide = arguments(
        &path,
        reference,
        &["--pc", "4", "--argument", "1", "--conditions"],
    );
    assert_eq!(from_caller(&wide), ["parameter[1]"]);
    assert!(labels(&wide, "call").is_empty());
    let standalone = arguments(&caller, reference, &["--pc", "4", "--argument", "0"]);
    assert_eq!(
        labels(&standalone, "boundary"),
        ["owner outside indexed input"]
    );
    assert_eq!(labels(&standalone, "input").len(), 4);
}

#[test]
fn an_invalid_range_does_not_relabel_raw_words_as_parameters_or_hide_other_sites() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("short.dex");
    let mut bytes = std::fs::read(fixture("atoms/invoke-word-order")).unwrap();
    // The first three-word call is followed by move-result and a five-word range.
    let prefix = [0x71, 0x30, 3, 0, 0x87, 9, 0x0a, 0, 0x77, 5];
    let mut starts = bytes
        .windows(prefix.len())
        .enumerate()
        .filter(|(_, data)| *data == prefix);
    let start = starts.next().unwrap().0;
    assert!(starts.next().is_none());
    bytes[start + 9] = 4;
    std::fs::write(&path, bytes).unwrap();
    for args in [&["--list"][..], &["--pc", "4", "--argument", "1"]] {
        let result = Command::new(env!("CARGO_BIN_EXE_diana"))
            .arg("trace-argument")
            .arg(&path)
            .args(["e0:l0:c0:m1", "--format", "json"])
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        let doc: Value = serde_json::from_slice(&result.stdout).unwrap();
        let nodes = doc["nodes"].as_array().unwrap();
        assert_eq!(doc["issues"].as_array().unwrap().len(), 1);
        assert!(labels(nodes, "unavailable")[0].contains("InvalidInvokeWordCount"));
        assert!(labels(nodes, "parameter").is_empty());
        if args.contains(&"--list") {
            assert_eq!(pcs(nodes, "site"), [0, 4, 10, 19]);
            assert_eq!(nodes.iter().filter(|n| n["layout"].is_object()).count(), 3);
        }
    }
    let unaffected = arguments(&path, "e0:l0:c0:m1", &["--pc", "0", "--argument", "1"]);
    assert_eq!(labels(&unaffected, "parameter"), ["parameter[2]"]);
}

#[test]
fn standalone_report_embeds_the_same_multidex_document_as_json() {
    let dir = tempfile::tempdir().unwrap();
    let apk = dir.path().join("test.apk");
    archive(
        &apk,
        &fixture("composite/argument-flow/caller"),
        &fixture("composite/argument-flow/helper"),
    );
    let report = dir.path().join("trace.html");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_diana"));
    cmd.arg("trace-argument").arg(&apk).args([
        "e0:l0:c0:m1",
        "--pc",
        "4",
        "--argument",
        "0",
        "--conditions",
        "--format",
        "json",
    ]);
    let json = cmd.output().unwrap();
    assert!(json.status.success());
    let output = Command::new(env!("CARGO_BIN_EXE_diana"))
        .arg("trace-argument")
        .arg(&apk)
        .args([
            "e0:l0:c0:m1",
            "--pc",
            "4",
            "--argument",
            "0",
            "--conditions",
            "--format",
            "html",
            "-o",
        ])
        .arg(&report)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    let html = std::fs::read_to_string(&report).unwrap();
    let data = html
        .split_once(r#"<script type="application/json" id="trace">"#)
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0;
    assert!(!data.contains('<'));
    assert_eq!(
        serde_json::from_str::<Value>(data).unwrap(),
        serde_json::from_slice::<Value>(&json.stdout).unwrap()
    );
    // A stale script hash breaks every offline report. Hash only the static
    // script text as parsed by HTML, independent of the selected trace.
    let verify = r#"
import base64, hashlib, pathlib, sys
html = pathlib.Path(sys.argv[1]).read_text(encoding='utf-8')
script = html.split('<script>', 1)[1].split('</script>', 1)[0]
digest = base64.b64encode(hashlib.sha256(script.encode('utf-8')).digest()).decode('ascii')
assert "script-src 'sha256-" + digest + "'" in html
"#;
    let status = Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args(["-c", verify])
        .arg(&report)
        .status()
        .unwrap();
    assert!(status.success());
}
