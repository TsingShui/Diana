"""Independently anchored checks for source-aligned APK oracle evidence."""

from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
from tarfile import TarInfo, open as open_tar
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZipFile

from corpus_oracles import (
    Unavailable, View, compare, load_cases, read_sources, register_arguments, verify_cases, verify_obligation, verify_source,
)
from evidence import file_digest

SOURCE_PATH = "sample/Example.java"
OWNER = "Lsample/Example;"
MEMBER = OWNER + "->example(Z)V"


def capture(body):
    return "class Example { void example(boolean choice) { " + body + " } }"


def invoke(name, descriptor, pc, owner=OWNER, arguments=None):
    return {
        "name": name, "descriptor": descriptor, "owner": owner, "pc": pc, "arguments": arguments or [],
    }


def case_for(text, mode, original, indexes=None):
    view = View(text)
    bounds = view.method_body(MEMBER)
    obligation = {
        "kind": mode, "id": "modeled-evidence", "description": "Explicit named effects",
        "targets": [{key: event[key] for key in ("owner", "name", "descriptor")} for event in original],
    }
    if indexes is not None:
        obligation["argument_indexes"] = indexes
    case = {"member": MEMBER, "obligations": [obligation]}
    expected = verify_obligation(obligation, case, view, bounds, view.calls(bounds), original)
    if "expected" not in expected or expected.get("status"):
        raise AssertionError(expected)
    return dict(case, verified=[expected])


class CorpusOraclesTest(unittest.TestCase):
    def test_nested_calls_use_evaluation_order_and_ignore_comments_and_sibling_overloads(self):
        case = case_for(capture("write(load());"), "call_sequence",
                        [invoke("load", "()I", 3), invoke("write", "(I)V", 9)])
        same = """
        class Example {
            void example(int choice) { write(3); }
            void example(boolean choice) {
                // write(load());
                int stored = load();
                write(stored);
            }
        }
        """
        result, = compare(case, {"text": same, "issues": [{"kind": "partial"}]})
        self.assertEqual(result["status"], "PASS")
        self.assertEqual([site["pc"] for site in result["expected"]["dex_sites"]], [3, 9])
        result, = compare(case, {"text": capture("write(3); load();")})
        self.assertEqual(result["status"], "FAIL")
        result, = compare(case, {"text": "class Example { void example(boolean choice); }"})
        self.assertEqual(result["status"], "UNCHECKED")

    def test_reordering_exclusive_branches_abstains(self):
        before = capture("if (choice) { first(); } else { second(); }")
        after = capture("if (!choice) { second(); } else { first(); }")
        original = [invoke("first", "()V", 2), invoke("second", "()V", 8)]
        result, = compare(case_for(before, "call_sequence", original), {"text": after})
        self.assertEqual(result["status"], "UNCHECKED")
        self.assertIn("mutually exclusive", result["detail"])

    def test_unrelated_exclusive_arms_do_not_mask_a_separate_order_change(self):
        reference = capture("first(); second(); if (choice) { third(); } else { fourth(); }")
        altered = capture("second(); first(); if (choice) { third(); } else { fourth(); }")
        originals = [invoke(name, "()V", i + 1) for i, name in
                     enumerate(("first", "second", "third", "fourth"))]
        result, = compare(case_for(reference, "call_sequence", originals), {"text": altered})
        self.assertEqual(result["status"], "FAIL")
        self.assertIn("first precedes second", result["detail"])

    def test_duplicate_calls_in_exclusive_arms_can_be_factored(self):
        before = capture("if (choice) { first(); } else { first(); }")
        after = capture("first();")
        original = [invoke("first", "()V", 2), invoke("first", "()V", 8)]
        view = View(before)
        bounds = view.method_body(MEMBER)
        obligation = {"id": "factored-effects", "kind": "call_sequence",
                      "description": "Both call sites", "targets": [invoke("first", "()V", 2)]}
        raw = {"member": MEMBER, "obligations": [obligation]}
        verified = verify_obligation(obligation, raw, view, bounds, view.calls(bounds), original)
        result, = compare(dict(raw, verified=[verified]), {"text": after})
        self.assertEqual(result["status"], "UNCHECKED")

    def test_explicit_transfer_abstains_only_on_order_that_cannot_be_aligned(self):
        source = capture("setup(); text.replace('a', 'b'); done();")
        original = [invoke("setup", "()V", 1), invoke("replace", "(CC)Ljava/lang/String;", 4,
                   "Ljava/lang/String;"), invoke("done", "()V", 8)]
        order = case_for(source, "call_sequence", original)
        argument = case_for(source, "char_arguments", original[1:2])
        recovered = capture("goto retry; done(); retry: setup(); text.replace(97, 98);")
        result, = compare(order, {"text": recovered})
        self.assertEqual(result["status"], "UNCHECKED")
        self.assertIn("explicit control transfers", result["detail"])
        self.assertEqual(result["observed"]["explicit_transfers"], [{"line": 1, "target": "retry"}])
        result, = compare(argument, {"text": recovered})
        self.assertEqual(result["status"], "FAIL")
        self.assertEqual(result["observed"]["argument_types"], [["int", "int"]])

        ordinary = capture('/* goto retry; */ done(); log("goto retry;"); setup(); text.replace(97, 98);')
        result, = compare(order, {"text": ordinary})
        self.assertEqual(result["status"], "FAIL")

    def test_nested_binary_constructor_requires_the_exact_original_owner(self):
        source = capture("new Request.Builder().execute();")
        original = [invoke("<init>", "()V", 1, "Lsample/net/Request$Builder;"),
                    invoke("execute", "()V", 4)]
        for mode in ("call_presence", "call_sequence"):
            case = case_for(source, mode, original)
            for display, status in (
                ("new Request.Builder().execute();", "PASS"),
                ("new sample.net.Request$Builder().execute();", "PASS"),
                ("new sample.net.Request$Builder<>().execute();", "PASS"),
                ("new sample.net.Request<String>.Builder<Integer>().execute();", "PASS"),
                ("new Request$Builder().execute();", "UNCHECKED"),
                ("new other.net.Request$Builder<>().execute();", "UNCHECKED"),
                ("new Different().execute();", "FAIL"),
            ):
                with self.subTest(mode=mode, display=display):
                    result, = compare(case, {"text": capture(display)})
                    self.assertEqual(result["status"], status)
                    if display.startswith("new sample.net.Request$Builder"):
                        self.assertEqual(result["observed"]["display_sites"][0]["constructor_spelling"],
                                         "sample.net.Request$Builder")

    def test_generic_constructor_names_and_outer_argument_counts(self):
        source = capture("consume(new Pair(read(), 2), 3);")
        original = [
            invoke("read", "()I", 1),
            invoke("<init>", "(II)V", 2, "Lsample/Pair;"),
            invoke("consume", "(Lsample/Pair;I)V", 3),
        ]
        for mode in ("call_presence", "call_sequence"):
            case = case_for(source, mode, original)
            for head in (
                "Pair",
                "Pair<>",
                "sample.Pair<String>",
                "sample.Pair<java.util.Map<String, java.util.List<? extends String[]>>, Integer>",
                "<java.util.List<String>> sample.Pair<>",
            ):
                with self.subTest(mode=mode, head=head):
                    result, = compare(case, {"text": capture(f"consume(new {head}(read(), 2), 3);")})
                    self.assertEqual(result["status"], "PASS")
                    self.assertEqual(
                        [(site["name"], site["arity"]) for site in result["observed"]["display_sites"]],
                        [("read", 0), ("new Pair", 2), ("consume", 2)],
                    )

    def test_angle_operators_and_invalid_suffixes_do_not_create_constructors(self):
        source = capture("new Pair(1, 2);")
        case = case_for(source, "call_presence", [invoke("<init>", "(II)V", 1, "Lsample/Pair;")])
        for body in (
            "report(first < (second), third > (fourth), total >> (bits));",
            "factory.<Pair>create(1, 2);",
            "new Different<>(1, 2);",
            "new Pair<>(1);",
            "new Pair<String,>(1, 2);",
            "new Pair<first + second>(1, 2);",
        ):
            with self.subTest(body=body):
                result, = compare(case, {"text": capture(body)})
                self.assertEqual(result["status"], "FAIL")
                self.assertEqual(result["observed"]["calls"], [])

    def test_constructor_head_bound_leaves_only_the_selected_body_unchecked(self):
        source = capture("new Pair(1, 2);")
        case = case_for(source, "call_presence", [invoke("<init>", "(II)V", 1, "Lsample/Pair;")])
        overlong = "new Pair<" + "Box<" * 256 + "String" + ">" * 257 + "(1, 2);"
        result, = compare(case, {"text": capture(overlong)})
        self.assertEqual(result["status"], "UNCHECKED")
        self.assertIn("token bound", result["detail"])
        sibling = source[:-1] + " void other() { " + overlong + " } }"
        result, = compare(case, {"text": sibling})
        self.assertEqual(result["status"], "PASS")

    def test_explicit_initializer_preserves_descriptor_arguments_and_call_order(self):
        original = [invoke("read", "()[I", 1),
                    invoke("<init>", "([II)V", 5, "Lsample/net/Request$Builder;"),
                    invoke("execute", "()V", 8)]
        source = capture("new Request.Builder(read(), 7).execute();")
        case = case_for(source, "call_sequence", original)
        staged = capture("""
            Request.Builder builder = allocate-instance Request.Builder;
            init-direct builder, Lsample/net/Request$Builder;-><init>([II)V, [read(), 7];
            builder.execute();
        """)
        result, = compare(case, {"text": staged})
        self.assertEqual(result["status"], "PASS")
        self.assertEqual(result["observed"]["display_sites"][1]["direct_initializer"],
                         "Lsample/net/Request$Builder;-><init>([II)V")
        for wrong in (staged.replace("sample/net/", "other/net/"), staged.replace("[II)V", "[IJ)V")):
            result, = compare(case, {"text": wrong})
            self.assertEqual(result["status"], "FAIL")

    def test_initializer_array_descriptor_does_not_hide_a_sibling_method(self):
        staged = """class Example {
            void sibling() { init-direct target, Lsample/Payload;-><init>([[B[[Ljava/lang/String;)V, [bytes, names]; }
            void example(boolean choice) { write(3); }
        }"""
        view = View(staged)
        self.assertEqual([site.name for site in view.calls(view.method_body(MEMBER))], ["write"])
        for broken in (staged.replace("[bytes, names]", "[bytes]"), staged.replace("init-direct", "other")):
            with self.assertRaises(Unavailable):
                View(broken)

    def test_char_overload_needs_a_known_type_in_the_selected_scope(self):
        before = capture("char[] values = getValues(); output.append(values[0]);")
        original = [invoke("append", "(C)V", 4, "Lsample/Output;")]
        case = case_for(before, "char_arguments", original)
        for expected, body in (
            ("PASS", "output.append((char) loaded);"),
            ("PASS", "output.append('A');"),
            ("FAIL", "output.append(65);"),
            ("UNCHECKED", "char[] values = getValues(); output.append(other.values[0]);"),
            ("UNCHECKED", "output.append('two');"),
            ("UNCHECKED", "output.append('A'); output.append(3);"),
        ):
            with self.subTest(expected=expected, body=body):
                result, = compare(case, {"text": capture(body)})
                self.assertEqual(result["status"], expected)
        sibling = "class Example { void sibling() { char[] values; } void example(boolean choice) { output.append(values[0]); } }"
        result, = compare(case, {"text": sibling})
        self.assertEqual(result["status"], "UNCHECKED")

    def test_original_argument_words_exclude_receivers_and_skip_wide_slots(self):
        facts = {3: ["integer", 10], 5: ["integer", 8]}
        self.assertEqual(register_arguments(0x406e, 0x5432, 0x6e, "(JI)V", facts),
                         [["integer", 10], ["integer", 8]])
        self.assertEqual(register_arguments(0x0474, 2, 0x74, "(JI)V", facts),
                         [["integer", 10], ["integer", 8]])

    def test_literals_and_static_fields_require_observed_value_witnesses(self):
        before = capture("next(8, CacheControl.FORCE_CACHE);")
        original = [invoke("next", "(ILsample/CacheControl;)V", 4,
                           arguments=[["integer", 8], ["field", "CacheControl", "FORCE_CACHE"]])]
        case = case_for(before, "argument_values", original, [0, 1])
        for expected, body in (
            ("PASS", "next(010, sample.CacheControl.FORCE_CACHE);"),
            ("FAIL", "next(10, CacheControl.FORCE_CACHE);"),
            ("FAIL", "next(8, CacheControl.FORCE_NETWORK);"),
            ("UNCHECKED", "next(value(), CacheControl.FORCE_CACHE);"),
        ):
            with self.subTest(expected=expected, body=body):
                result, = compare(case, {"text": capture(body)})
                self.assertEqual(result["status"], expected)

    def test_fragment_parameter_type_is_read_from_the_declaration(self):
        member = OWNER + "->consume(C)V"
        view = View("void consume(final char symbol) { print(symbol); }")
        bounds = view.method_body(member)
        self.assertEqual(view.argument_type(("symbol",), bounds, member), "char")
        self.assertIsNone(view.argument_type(("other",), bounds, member))
        shadowed = View("void consume(char c) { { int c = 4; print(c); } }")
        self.assertIsNone(shadowed.argument_type(("c",), shadowed.method_body(member), member))

    def test_zero_word_keeps_its_float_parameter_and_sign(self):
        case = case_for(capture("send(0);"), "argument_values",
                        [invoke("send", "(F)V", 3, arguments=[["integer", 0]])], [0])
        for expression, expected in (("0.0f", "PASS"), ("0F", "PASS"), ("-0.0f", "UNCHECKED"),
                                     ("0.1f", "UNCHECKED"), ("1", "FAIL")):
            with self.subTest(expression=expression):
                result, = compare(case, {"text": capture(f"send({expression});")})
                self.assertEqual(result["status"], expected)
        integer = case_for(capture("send(0);"), "argument_values",
                           [invoke("send", "(I)V", 1, arguments=[["integer", 0]])], [0])
        result, = compare(integer, {"text": capture("send(0.0f);")})
        self.assertEqual(result["status"], "UNCHECKED")

    def test_local_static_field_witness_rejects_rebinding_and_missing_dominance(self):
        case = case_for(capture("send(Mode.ON);"), "argument_values",
                        [invoke("send", "(Lsample/Mode;)V", 4, arguments=[["field", "Mode", "ON"]])], [0])
        for body, expected in (
            ("Mode m = Mode.ON; send(m);", "PASS"),
            ("Mode m = Mode.OFF; send(m);", "FAIL"),
            ("Mode m = Mode.ON; m = Mode.OFF; send(m);", "UNCHECKED"),
            ("Mode m = Mode.ON; if (choice) { m = Mode.OFF; } send(m);", "UNCHECKED"),
            ("if (choice) { Mode m = Mode.ON; } send(m);", "UNCHECKED"),
            ("send(m); Mode m = Mode.ON;", "UNCHECKED"),
            ("Mode m = Mode.ON; { Mode m = Mode.ON; send(m); }", "UNCHECKED"),
        ):
            with self.subTest(body=body):
                result, = compare(case, {"text": capture(body)})
                self.assertEqual(result["status"], expected)

    def test_inlined_character_result_needs_an_independent_unique_producer(self):
        member = OWNER + "->test(Lsample/Buffer;I)V"
        before = "void test(Buffer text, int off) { char v = text.read(off); send(v); }"
        source = View(before)
        bounds = source.method_body(member)
        producer = invoke("read", "(I)C", 5, "Lsample/Buffer;")
        consumer = invoke("send", "(C)V", 9, arguments=[["result", 5]])
        obligation = {"id": "char", "kind": "char_arguments", "description": "char view",
                      "targets": [{"owner": OWNER, "name": "send", "descriptor": "(C)V"}]}
        case = {"member": member, "obligations": [obligation]}
        for original, expression, outcome in (
            ([producer, consumer], "text.read(off)", "PASS"),
            ([producer, consumer], "other.read(off)", "UNCHECKED"),
            ([producer, consumer], "text.read(unknown)", "UNCHECKED"),
            ([producer, consumer], "text.value(off)", "UNCHECKED"),
            ([producer, consumer], "(int) text.read(off)", "FAIL"),
            ([producer, {**consumer, "arguments": [None]}], "text.read(off)", "UNCHECKED"),
            ([producer, {**producer, "pc": 1}, consumer], "text.read(off)", "UNCHECKED"),
        ):
            with self.subTest(original=original, expression=expression):
                verified = verify_obligation(obligation, case, source, bounds, source.calls(bounds), original)
                text = "void test(Buffer text, int off) { send(" + expression + "); }"
                result, = compare(dict(case, verified=[verified]), {"text": text})
                self.assertEqual(result["status"], outcome)

    def test_duplicate_or_changed_source_member_cannot_establish_oracle(self):
        source = capture("consume();").encode("utf-8")
        method = {"member": MEMBER, "source": {
            "path": SOURCE_PATH, "start_line": 1, "end_line": 1, "sha256": sha256(source).hexdigest(),
        }}
        _, _, sites = verify_source(method, source)
        self.assertEqual([site.name for site in sites], ["consume"])
        with self.assertRaisesRegex(ValueError, "pinned fingerprint"):
            verify_source(method, source + b" ")
        with TemporaryDirectory() as directory:
            tar = Path(directory) / "source.tar.gz"
            with open_tar(tar, "w:gz") as out:
                for name in (SOURCE_PATH, SOURCE_PATH, "sample/Neighbor.java"):
                    header = TarInfo("release/" + name)
                    header.size = len(source)
                    out.addfile(header, BytesIO(source))
            self.assertEqual(read_sources(tar, "release", (SOURCE_PATH, "sample/Neighbor.java")),
                             {SOURCE_PATH: None, "sample/Neighbor.java": source})

    def provenance_fixture(self, directory):
        fixture = Path(__file__).resolve().parents[1] / "fixtures" / "atoms" / "invoke-basic"
        root = Path(directory)
        artifact = root / "input.apk"
        archive = root / "source.tar.gz"
        path = "main/src/main/java/fixture/InvokeBasic.java"
        source = (fixture / "InvokeBasic.java").read_bytes()
        with ZipFile(artifact, "w") as output:
            output.write(fixture / "classes.dex", "classes.dex")
        with open_tar(archive, "w:gz") as output:
            for name, data in ((path, source), ("alternative/" + path, source + b"\x00")):
                entry = TarInfo("release/" + name)
                entry.size = len(data)
                output.addfile(entry, BytesIO(data))
        methods = []
        for identifier, name, start, end, call, target_owner, descriptor in (
            (8, "staticCall", 26, 28, "abs", "Ljava/lang/Math;", "(I)I"),
            (6, "listCall", 46, 50, "size", "Ljava/util/List;", "()I"),
        ):
            methods.append({
                "at": f"e0:l0:c2:m{identifier}", "member": f"Lfixture/InvokeBasic;->{name}(I)I",
                "source": {"path": path, "start_line": start, "end_line": end, "sha256": sha256(source).hexdigest()},
                "obligations": [{
                    "kind": "call_presence", "id": "calls", "description": "The selected invocation",
                    "targets": [{"name": call, "owner": target_owner, "descriptor": descriptor}],
                }],
            })
        return artifact, archive, {"input_sha256": file_digest(artifact), "methods": methods}

    def test_corrupt_source_keeps_original_identity_and_healthy_sibling(self):
        with TemporaryDirectory() as directory:
            artifact, source, cases = self.provenance_fixture(directory)
            first, second = cases["methods"]
            first["source"]["path"] = "alternative/" + first["source"]["path"]
            checked = verify_cases(cases, artifact, source, "release")
        failed, healthy = [checked[item["at"]] for item in (first, second)]
        self.assertTrue(failed["original_verified"])
        self.assertFalse(failed["source_verified"])
        self.assertNotIn("original_error", failed)
        self.assertIn("fingerprint", failed["source_error"])
        self.assertEqual(failed["verified"][0]["status"], "SETUP_ERROR")
        self.assertTrue(healthy["original_verified"])
        self.assertTrue(healthy["source_verified"])
        self.assertIn("expected", healthy["verified"][0])

    def test_wrong_physical_locator_keeps_source_and_healthy_sibling(self):
        with TemporaryDirectory() as directory:
            artifact, source, cases = self.provenance_fixture(directory)
            first, second = cases["methods"]
            first["at"] = "e0:l0:c2:m7"
            checked = verify_cases(cases, artifact, source, "release")
        failed, healthy = [checked[item["at"]] for item in (first, second)]
        self.assertFalse(failed["original_verified"])
        self.assertTrue(failed["source_verified"])
        self.assertNotIn("source_error", failed)
        self.assertIn("locator and descriptor", failed["original_error"])
        self.assertEqual(failed["verified"][0]["status"], "SETUP_ERROR")
        self.assertTrue(healthy["original_verified"])
        self.assertTrue(healthy["source_verified"])
        self.assertIn("expected", healthy["verified"][0])

    def test_pinned_apk_mismatch_is_a_setup_error(self):
        with TemporaryDirectory() as directory:
            artifact, source, cases = self.provenance_fixture(directory)
            cases["input_sha256"] = "0" * 64
            checked = verify_cases(cases, artifact, source, "release")
        for case in checked.values():
            self.assertFalse(case["original_verified"])
            self.assertTrue(case["source_verified"])
            self.assertIn("pinned", case["original_error"])
            result, = compare(case, {"text": capture("consume();")})
            self.assertEqual(result["status"], "SETUP_ERROR")
            self.assertIn("pinned", result["detail"])

    def test_manifest_accepts_legal_array_call_owners(self):
        targets = [{"owner": "[I", "name": "clone", "descriptor": "()Ljava/lang/Object;"}]
        manifest = {
            "schema_version": 1, "input_sha256": "0" * 64, "source_revision": "0" * 40,
            "methods": [{
                "at": "e0:l0:c0:m0", "member": MEMBER,
                "source": {"path": SOURCE_PATH, "start_line": 1, "end_line": 1, "sha256": "0" * 64},
                "obligations": [{"id": "array-clone", "kind": "call_presence",
                                 "description": "Preserve array clone", "targets": targets}],
            }],
        }
        with TemporaryDirectory() as directory:
            path = Path(directory) / "cases.json"
            for owner in ("[I", "[Ljava/lang/String;", "[[Lsample/Outer$Element;", "[Lsample/名称;", "[" * 255 + "I"):
                with self.subTest(owner=owner):
                    targets[0]["owner"] = owner
                    path.write_text(json.dumps(manifest))
                    self.assertEqual(load_cases(path), manifest)
            for owner in ("[", "[V", "[II", "I", "[Ljava/lang/String", "[L;", "[Lsample//Element;",
                          "[Lsample/;", "[Lsample/Bad+Name;", "[Lsample/Bad\nName;", "[" * 256 + "I"):
                with self.subTest(owner=owner):
                    targets[0]["owner"] = owner
                    path.write_text(json.dumps(manifest))
                    with self.assertRaisesRegex(ValueError, "invalid call owner"):
                        load_cases(path)

    def test_manifest_pins_distinct_original_methods(self):
        path = Path(__file__).with_name("corpora") / "antennapod-3.12.3.cases.json"
        cases = load_cases(path)
        self.assertEqual(len(cases["methods"]), 14)
        for method in cases["methods"]:
            source = method["source"]
            self.assertIn(cases["source_revision"], source["url"])
            self.assertIn(f"#L{source['start_line']}-L{source['end_line']}", source["url"])


if __name__ == "__main__":
    unittest.main()
