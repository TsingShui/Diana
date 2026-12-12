//! Ordinary Engine checks for the paired fixtures under quality/fixtures.
//! Their DecBench scenarios also execute the displayed methods and compare
//! the full result, ordered calls, argument values and exception identity.
mod support;

use diana_decomp::{MethodSelector, Request};

#[derive(Clone, Copy)]
struct Fixture(&'static [u8], &'static str);

macro_rules! fixture {
    ($path:literal, $owner:literal) => {
        Fixture(
            include_bytes!(concat!("../../../quality/fixtures/", $path, "/classes.dex")),
            $owner,
        )
    };
}

const WORDS: Fixture = fixture!("branches/word-lifetimes", "LWordLifetimes;");
const CONTROL: Fixture = fixture!("branches/word-lifetimes-control", "LWordLifetimesControl;");
const HANDLER: Fixture = fixture!("exceptions/handler-lifetimes", "LHandlerLifetimes;");
const NESTED: Fixture = fixture!(
    "exceptions/handler-lifetimes-nested",
    "LHandlerLifetimesNested;"
);
const ANCHOR: Fixture = fixture!("exceptions/join-copy-anchor", "LJoinCopyAnchor;");
const ROTATION: Fixture = fixture!("exceptions/join-copy-rotation", "LJoinCopyRotation;");

impl Fixture {
    fn read(self, name: &str) -> String {
        let engine = support::engine(self.0);
        let class = support::class(self.0, &engine, self.1);
        let source = engine
            .class_source(Request {
                class,
                method: Some(MethodSelector {
                    name: name.encode_utf16().collect(),
                    prototype: "(II)I".encode_utf16().collect(),
                }),
            })
            .expect("original method");
        assert!(
            source.failures.is_empty(),
            "{}->{name} {:?}",
            self.1,
            source.failures
        );
        let (_, method) = source
            .text
            .split_once(&format!("int {name}("))
            .expect("original declaration");
        let (body, _) = method.split_once("\n    }").expect("method body");
        assert!(body.contains("return "), "{body}");
        body.to_owned()
    }
}

fn once(text: &str, tag: u8) -> usize {
    let needle = format!(".mark({tag},");
    assert_eq!(text.matches(&needle).count(), 1, "{text}");
    text.find(&needle).unwrap()
}

#[test]
fn branch_anchors_do_not_replay_a_join_after_its_consumer() {
    let anchor = ANCHOR.read("evaluate");
    let rotation = ROTATION.read("evaluate");
    for (text, fault_tag) in [(&anchor, 6), (&rotation, 9)] {
        once(text, 5);
        once(text, fault_tag);
        assert!(text.contains("catch (IllegalArgumentException"), "{text}");
    }
    // Neither path in the first input has a second assignment after the
    // subtraction, and the rotation has only one increment.
    let normal = anchor.split_once("catch").unwrap().0;
    let difference = normal.rsplit_once(" - ").unwrap().1;
    assert!(!difference.contains(" = "), "{normal}");
    assert_eq!(rotation.matches(" + 1").count(), 1, "{rotation}");
    let after_increment = rotation.split_once(" + 1").unwrap().1;
    assert!(!after_increment.contains("3 - "), "{rotation}");
    assert!(after_increment.matches(" = ").count() <= 1, "{rotation}");
}

#[test]
fn each_comparison_evaluates_its_two_producers_once_even_with_two_consumers() {
    for fixture in [WORDS, CONTROL] {
        let body = fixture.read("oneTest");
        assert!(once(&body, 7) < once(&body, 8), "{body}");
        once(&body, 11);
        once(&body, 4);
    }
    let caught = CONTROL.read("caughtTest");
    let catch = caught.find("catch (").unwrap();
    assert!(once(&caught, 7) < once(&caught, 8) && once(&caught, 8) < catch);
    let short = CONTROL.read("shortCircuit");
    assert!(once(&short, 7) < once(&short, 3) && once(&short, 3) < once(&short, 1));
}

#[test]
fn word_operands_and_implied_comparisons_follow_the_selected_occurrence() {
    for fixture in [WORDS, CONTROL] {
        let bits = fixture.read("words");
        assert!(bits.contains(" ^ "), "{bits}");
        assert!(!bits.contains("true") && !bits.contains("false"), "{bits}");
        let body = fixture.read("implied");
        // Both contradictory arms are unreachable from the original
        // comparisons, including when a different helper implementation runs.
        assert!(!body.contains("value"), "{body}");
        assert!(
            !body.contains(".mark(9,") && !body.contains(".mark(6,"),
            "{body}"
        );
    }
}

#[test]
fn loop_and_switch_keep_entry_words_until_their_last_read() {
    let loop_body = CONTROL.read("carried");
    let x = loop_body
        .split_once(',')
        .unwrap()
        .0
        .strip_prefix("int ")
        .unwrap();
    let (before_return, result) = loop_body.split_once("return ").unwrap();
    assert!(result.contains(&format!("{x} + 2")), "{loop_body}");
    assert!(!before_return
        .lines()
        .any(|line| line.trim().starts_with(&format!("{x} = "))));
    let carried = WORDS.read("carried");
    let prefix = &carried[..once(&carried, 5)];
    assert!(
        prefix.contains(" - ") || prefix.contains(" -= "),
        "{carried}"
    );
    for fixture in [WORDS, CONTROL] {
        let entries = fixture.read("entries");
        assert!(
            entries.contains(" + ") && entries.contains("return "),
            "{entries}"
        );
        let swap = fixture.read("swap");
        let (first, second) = if fixture.1 == WORDS.1 { (3, 4) } else { (7, 8) };
        assert!(once(&swap, first) < once(&swap, second), "{swap}");
    }
}

#[test]
fn a_throw_observes_exactly_the_assignments_completed_before_it() {
    let commit = HANDLER.read("commit");
    assert!(once(&commit, 2) < commit.find(" -= ").unwrap(), "{commit}");
    assert!(once(&commit, 9) > commit.find("catch (").unwrap());
    let rotated = NESTED.read("commit");
    assert!(once(&rotated, 5) < rotated.find('~').unwrap());
    assert!(once(&rotated, 8) > rotated.find("catch (").unwrap());

    for fixture in [HANDLER, NESTED] {
        let single = fixture.read("once");
        once(&single, 7);
        let snapshot = fixture.read("snapshot");
        let catch = snapshot.find("catch (").unwrap();
        assert!(once(&snapshot, 6) < catch && catch < once(&snapshot, 7));
        let relay = fixture.read("relay");
        assert!(relay.rfind(".mark(2,").unwrap() > relay.find("catch (").unwrap());
        let protected = fixture.read("protectedRead");
        assert!(once(&protected, 5) < protected.find("catch (").unwrap());
        let landing = fixture.read("landing");
        let (main, cleanup) = landing.split_once("catch (Throwable").unwrap();
        once(main, 1);
        let (exceptional, normal) = cleanup.split_once("throw ").unwrap();
        for path in [exceptional, normal] {
            assert!(once(path, 6) < once(path, 8));
            once(path, 7);
        }
    }
    let late = NESTED.read("throwingJoin");
    assert!(once(&late, 12) < late.find("catch (").unwrap());
}

const RESULTS: Fixture = fixture!("exceptions/cleanup-results", "LCleanupResults;");
const OUTER: Fixture = fixture!(
    "exceptions/cleanup-results-nested",
    "LCleanupResultsNested;"
);
const LATCHES: Fixture = fixture!("exceptions/loop-continuations", "LLoopContinuations;");
const FALLTHROUGH: Fixture = fixture!("branches/switch-continuations", "LSwitchContinuations;");
const TESTS: Fixture = fixture!("branches/comparison-edges", "LComparisonEdges;");
const GUARDED: Fixture = fixture!(
    "branches/comparison-edges-protected",
    "LComparisonEdgesProtected;"
);

#[test]
fn an_exit_reading_the_cleanup_result_cannot_return_before_it_is_produced() {
    let text = RESULTS.read("afterLoop");
    let cleanup = text.find("finally {").unwrap();
    assert!(once(&text, 5) < cleanup);
    assert!(cleanup < once(&text, 6));
    assert!(once(&text, 6) < once(&text, 11));
    assert!(once(&text, 11) < text.find("return ").unwrap(), "{text}");
    let write = RESULTS.read("escapingWrite");
    assert!(once(&write, 9) < write.find(".mark(10,").unwrap());
    assert!(write.rfind(".mark(10,").unwrap() < once(&write, 3));
    for (body, tag) in [(RESULTS.read("rethrow"), 14), (RESULTS.read("reset"), 12)] {
        assert!(body.contains("catch (IllegalArgumentException"));
        assert!(body.contains(&format!(".mark({tag},")));
    }
}

#[test]
fn outer_handler_inputs_and_optional_cleanup_prefixes_keep_their_own_origins() {
    for name in ["capture", "adapter"] {
        let body = OUTER.read(name);
        assert!(once(&body, 4) < once(&body, 5));
        assert!(once(&body, 5) < body.find(".mark(10,").unwrap());
        assert!(body.rfind(".mark(10,").unwrap() < once(&body, 11));
    }
    let split = OUTER.read("split");
    assert!(once(&split, 5) < once(&split, 6));
    assert!(once(&split, 6) < once(&split, 14));
    let text = OUTER.read("suffix");
    let cleanup: Vec<_> = text
        .split(".mark(")
        .skip(1)
        .map(|rest| rest.split_once(',').unwrap().0)
        .collect();
    // A retained normal copy and its rethrow must each call 7 before 16.
    assert!(
        cleanup == ["13", "7", "16", "7", "16"] || cleanup == ["13", "7", "16"],
        "{text}"
    );
}

#[test]
fn three_iterations_include_the_shared_updates_and_integer_operations() {
    let text = LATCHES.read("rejoin");
    assert!(text.contains("< 3") && text.contains("++"), "{text}");
    assert!(text.contains("catch (IllegalArgumentException"));
    assert!(once(&text, 7) < once(&text, 11));
    assert!(once(&text, 11) < once(&text, 5));
    assert!(once(&text, 5) < once(&text, 6));
    let previous = LATCHES.read("previous");
    assert!(once(&previous, 1) < once(&previous, 8));
    assert!(once(&previous, 8) < once(&previous, 3));
    let words = LATCHES.read("integer");
    assert!(
        (words.contains(" ^ ") || words.contains(" ^= ")) && !words.contains("boolean "),
        "{words}"
    );
    for name in ["rotate", "oldWord", "beforeUpdate", "nestedJoin"] {
        let body = FALLTHROUGH.read(name);
        assert!(body.contains("switch ("), "{body}");
        assert!(!body.contains("goto "), "{body}");
    }
}

#[test]
fn adjacent_test_pruning_keeps_changed_operands_and_additional_entry_edges() {
    let exclusive = TESTS.read("exclusive");
    once(&exclusive, 12);
    once(&exclusive, 5);
    once(&exclusive, 11);
    for dead in [1, 2, 7] {
        assert!(
            !exclusive.contains(&format!(".mark({dead},")),
            "{exclusive}"
        );
    }
    for name in ["changed", "multiple"] {
        let text = TESTS.read(name);
        for tag in [1, 2, 3] {
            assert!(text.contains(&format!(".mark({tag},")), "{text}");
        }
    }
    for (name, unreachable) in [("unequal", 16), ("swapped", 9)] {
        let body = GUARDED.read(name);
        assert!(!body.contains(&format!(".mark({unreachable},")), "{body}");
        assert!(!body.contains("value"), "{body}");
    }
    let handler = GUARDED.read("handler");
    for tag in [3, 8, 9, 10, 11] {
        once(&handler, tag);
    }
    let repeated = GUARDED.read("repeated");
    for tag in [8, 12, 13] {
        once(&repeated, tag);
    }
}

#[test]
fn handler_only_constants_do_not_overwrite_live_inputs_before_a_call() {
    let simple = fixture!("exceptions/handler-inputs", "LHandlerInputs;");
    let nested = fixture!("exceptions/handler-inputs-nested", "LHandlerInputsNested;");
    for (name, last) in [("keep", 12), ("replace", 8)] {
        let body = simple.read(name);
        let parameter = body
            .split_once(", int ")
            .unwrap()
            .1
            .split_once(')')
            .unwrap()
            .0;
        let call = once(&body, last);
        let normal = body.split_once("catch (").unwrap().0;
        assert!(
            !normal[..call].contains(&format!("{parameter} = ")),
            "{body}"
        );
        assert!(normal[call..].contains(parameter), "{body}");
    }
    let predicate = simple.read("predicate");
    let guard = once(&predicate, 6);
    assert!(guard < once(&predicate, 9), "{predicate}");
    assert!(!predicate[..guard].contains(" = 1;"), "{predicate}");
    let pending = nested.read("pending");
    let guarded = pending.split_once("try {").unwrap().1;
    let test = once(guarded, 8);
    assert!(!guarded[..test].contains(" = 0;"), "{pending}");
    assert!(test < once(guarded, 1), "{pending}");
    let catch = guarded.split_once("catch (").unwrap().1;
    let before_throw = catch.split_once("throw ").unwrap().0;
    assert!(once(before_throw, 6) < once(before_throw, 10), "{pending}");
    let arm = nested.read("arm");
    assert!(once(&arm, 7) < once(&arm, 9) && once(&arm, 9) < once(&arm, 11));
    let observed = nested.read("observe");
    assert!(once(&observed, 10) < once(&observed, 11) && once(&observed, 11) < once(&observed, 12));
    assert!(observed.contains(".mark(13,"), "{observed}");
}

#[test]
fn shared_loop_updates_follow_both_the_normal_arm_and_the_catch() {
    let simple = fixture!("exceptions/loop-snapshots", "LLoopSnapshots;");
    let nested = fixture!("exceptions/loop-snapshots-nested", "LLoopSnapshotsNested;");
    let restored = simple.read("restore");
    assert!(once(&restored, 11) < restored.find("catch (").unwrap());
    for (fixture, name, tag) in [
        (simple, "rotate", 11),
        (nested, "late", 11),
        (nested, "carried", 4),
    ] {
        let body = fixture.read(name);
        assert!(body.contains("< 3") && body.contains("++"), "{body}");
        assert!(once(&body, tag) < body.find("catch (").unwrap(), "{body}");
        assert!(once(&body, 5) < once(&body, 6), "{body}");
        if name == "late" {
            assert!(once(&body, 12) < body.find("catch (").unwrap(), "{body}");
        }
    }
}

#[test]
fn known_short_circuit_results_still_evaluate_the_left_operand() {
    let plain = fixture!("branches/guard-snapshots", "LGuardSnapshots;");
    let nested = fixture!("branches/guard-snapshots-nested", "LGuardSnapshotsNested;");
    for (fixture, name) in [(plain, "prefix"), (nested, "protectedPrefix")] {
        let body = fixture.read(name);
        let calls = [1, 8, 9, 11, 12].map(|tag| once(&body, tag));
        assert!(calls.windows(2).all(|pair| pair[0] < pair[1]), "{body}");
        if name == "protectedPrefix" {
            let protected = body.find("try {").unwrap();
            assert!(calls[0] < protected && protected < calls[1]);
            let handler = body.find("catch (").unwrap();
            assert!(calls[4] < handler && handler < once(&body, 13));
        }
    }
    let joined = plain.read("join");
    let compare = joined.find(">=").unwrap();
    assert!(once(&joined, 9) < compare && compare < once(&joined, 3));
    assert_eq!(joined.matches(">=").count(), 1, "{joined}");
    assert!(plain.read("route").contains(".mark(9,"));
    let handler = nested.read("handler");
    assert!(once(&handler, 3) < once(&handler, 10));
    let split = nested.read("split");
    assert!(once(&split, 4) < once(&split, 5) && once(&split, 11) < once(&split, 12));
}

#[test]
fn a_boolean_seed_and_a_word_consumer_survive_loop_merges() {
    let simple = fixture!("branches/loop-flags", "LLoopFlags;");
    let nested = fixture!("branches/loop-flags-nested", "LLoopFlagsNested;");
    for (fixture, names) in [
        (simple, ["word", "use", "test"]),
        (nested, ["probe", "reverse", "routed"]),
    ] {
        for name in names {
            let body = fixture.read(name);
            assert_eq!(body.matches(".isBelow(").count(), 1, "{body}");
            assert!(body.find(".isBelow(").unwrap() < once(&body, 4), "{body}");
            for line in body
                .lines()
                .filter_map(|line| line.trim().strip_prefix("int "))
            {
                if let Some((word, _)) = line.split_once(" = ") {
                    assert!(!body.contains(&format!("(!{word})")), "{body}");
                    assert!(!body.contains(&format!(", {word} ? 1 : 0)")), "{body}");
                }
            }
        }
    }
}

#[test]
fn outer_catches_cover_the_pending_exception_and_the_cleanup() {
    let plain = fixture!("exceptions/cleanup-copies", "LCleanupCopies;");
    let nested = fixture!("exceptions/cleanup-copies-nested", "LCleanupCopiesNested;");
    let empty = plain.read("emptyEntry");
    assert!(!empty.contains(".mark(2,"), "{empty}");
    assert!(once(&empty, 1) < empty.find("finally").unwrap(), "{empty}");
    assert!(once(&empty, 8) < once(&empty, 15), "{empty}");
    assert!(
        once(&empty, 15) < empty.find("catch (IllegalArgumentException").unwrap(),
        "{empty}"
    );
    let shared = nested.read("sharedEntry");
    assert!(!shared.contains(".mark(2,"), "{shared}");
    let (body, pending) = shared.split_once("catch (Throwable").unwrap();
    // A failing cleanup on success must not be caught by the same cleanup.
    assert!(!body.contains(".mark(8,"), "{shared}");
    let (exceptional, normal) = pending.split_once("throw ").unwrap();
    for arm in [exceptional, normal] {
        assert!(once(arm, 8) < once(arm, 15), "{shared}");
    }
    let commit = plain.read("commit");
    assert!(once(&commit, 3) < once(&commit, 4) && once(&commit, 5) < once(&commit, 9));
    let compare = plain.read("compare");
    assert!(once(&compare, 4) < once(&compare, 9), "{compare}");
    let reset = plain.read("reset");
    assert!(once(&reset, 3) < once(&reset, 4) && once(&reset, 4) < once(&reset, 9));
}

#[test]
fn each_landing_keeps_its_own_incoming_state() {
    let nested = fixture!("exceptions/cleanup-copies-nested", "LCleanupCopiesNested;");
    for name in ["paired", "offset"] {
        let body = nested.read(name);
        assert!(once(&body, 7) < once(&body, 14), "{body}");
        let (protected, after) = body.split_once("catch (IllegalArgumentException").unwrap();
        assert!(protected.contains(".mark(14,"), "{body}");
        once(after, 9);
        if name == "offset" {
            let inner = once(protected, 14);
            let outer = once(protected, 15);
            assert!(
                inner < outer || protected[outer..inner].ends_with("CleanupCopiesNested"),
                "{body}"
            );
            once(after, 10);
        }
    }
    let pending = nested.read("pending");
    assert!(once(&pending, 4) < once(&pending, 12), "{pending}");
    assert!(once(&pending, 12) < once(&pending, 13), "{pending}");
    let dispatch = nested.read("dispatch");
    assert!(once(&dispatch, 11) < dispatch.find(".mark(5,").unwrap());
    for cleanup in dispatch.split(".mark(5,").skip(1) {
        assert!(once(cleanup, 6) < once(cleanup, 7), "{dispatch}");
        assert!(once(cleanup, 7) < once(cleanup, 14), "{dispatch}");
    }
}

#[test]
fn branch_chains_retain_live_operands_and_skip_only_the_impossible_arm() {
    let plain = fixture!("branches/guard-chains", "LGuardChains;");
    let guarded = fixture!(
        "exceptions/guard-chains-protected",
        "LGuardChainsProtected;"
    );
    for name in ["continueOrBreak", "guarded"] {
        let body = plain.read(name);
        assert!(once(&body, 4) < once(&body, 5), "{body}");
        assert!(body.contains("< 3") && body.contains("++"), "{body}");
    }
    let middle = plain.read("intervening");
    assert!(!middle.contains(".mark(11,"), "{middle}");
    once(&middle, 8);
    let compose = guarded.read("compose");
    assert!(once(&compose, 1) < once(&compose, 2) && once(&compose, 2) < once(&compose, 7));
    for (body, unreachable) in [
        (compose, 5),
        (guarded.read("reversed"), 11),
        (guarded.read("alternative"), 9),
    ] {
        assert!(!body.contains(&format!(".mark({unreachable},")), "{body}");
        assert!(!body.contains("value"), "{body}");
    }
}
