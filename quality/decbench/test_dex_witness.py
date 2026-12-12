"""Independent reachability and effect checks for bounded raw DEX witnesses."""

from dataclasses import replace
from pathlib import Path
from struct import pack
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from zipfile import ZipFile

from dex_truth import methods
from dex_witness import (
    Execution, Fault, Instruction, MAX_STEPS, Program, Raised, Ref, Scenario, Unavailable,
    decode_instructions, evaluate,
)
from evidence import file_digest

FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "exceptions" / "response-close-snapshots" / "classes.dex"
OWNER = "Lfixture/ResponseClose;"
MEMBER = OWNER + "->response(I)I"
HANDLE = Ref("handle", "Lfixture/ViewHandle;")
THROWABLE = "Ljava/lang/Throwable;"
OBJECT = "Ljava/lang/Object;"
EXCEPTION = "Ljava/lang/Exception;"
IO = Fault("io", "Ljava/io/IOException;", (EXCEPTION, THROWABLE, OBJECT))
INTERRUPTED = Fault("interrupted", "Ljava/io/InterruptedIOException;", (IO.descriptor, EXCEPTION, THROWABLE, OBJECT))
CLOSE = Fault("close", "Ljava/lang/IllegalStateException;", ("Ljava/lang/RuntimeException;", EXCEPTION, THROWABLE, OBJECT))
INT_MIN = -(1 << 31)
INT_MAX = (1 << 31) - 1


class ResponseFixture:
    def __init__(self, mode):
        self.mode = mode
        self.events = []

    def static_field(self, member):
        raise Unavailable(f"unmodeled field {member}")

    def allocate(self, owner):
        raise Unavailable(f"unmodeled owner {owner}")

    def call(self, member, receiver, arguments):
        if member == (OWNER, "acquire", "(I)" + HANDLE.descriptor) and arguments == (self.mode,):
            self.events.append("acquire")
            if self.mode == 4:
                raise Raised(IO)
            return HANDLE
        if member == (OWNER, "log", "(" + THROWABLE + ")V") and arguments == (IO,):
            self.events.append("log-io")
            return None
        if receiver != HANDLE:
            raise Unavailable("unexpected handle identity")
        if member == (HANDLE.descriptor, "ready", "()Z"):
            self.events.append("ready")
            return int(self.mode != 1)
        if member == (HANDLE.descriptor, "read", "()I"):
            self.events.append("read")
            if self.mode == 2:
                raise Raised(IO)
            if self.mode in (3, 5):
                raise Raised(INTERRUPTED)
            if self.mode == 6:
                raise Unavailable("fixture does not model this read")
            return 7
        if member == (HANDLE.descriptor, "close", "()V"):
            self.events.append("close")
            if self.mode == 5:
                raise Raised(CLOSE)
            return None
        raise Unavailable(f"unmodeled call {member}")

    def finish(self, value, fault):
        self.events.append("throw-" + fault.name if fault else f"return-{value}")


def behavior(mode, trace):
    return Scenario(str(mode), (mode,), lambda: ResponseFixture(mode), tuple(trace.split()))


def decode_words(words):
    dex = SimpleNamespace(data=pack(f"<{len(words)}H", *words))
    return decode_instructions(dex, 0, len(words))


class DexWitnessTest(unittest.TestCase):
    def run_fixture(self, scenarios, checksum=None, member=MEMBER, fixture=FIXTURE, original=MEMBER):
        with TemporaryDirectory() as directory:
            artifact = Path(directory) / "input.apk"
            with ZipFile(artifact, "w") as archive:
                archive.write(fixture, "classes.dex")
            at = next(at for at, name in methods(fixture) if name == original)
            return evaluate(artifact, input_sha256=checksum or file_digest(artifact),
                            at=at, member=member, scenarios=scenarios)

    def test_branch_and_catch_order_from_existing_dex(self):
        rows = self.run_fixture([
            behavior(0, "acquire ready read close return-7"),
            behavior(1, "acquire ready close return--1"),
            behavior(2, "acquire ready read log-io close return--1"),
            behavior(3, "acquire ready read close throw-interrupted"),
            behavior(4, "acquire log-io return--1"),
            behavior(5, "acquire ready read close throw-close"),
            behavior(6, "acquire ready read"),
        ])
        self.assertEqual([row["status"] for row in rows], ["PASS"] * 6 + ["UNCHECKED"])
        traces = [row["trace"] for row in rows]
        self.assertTrue(any(site["op"] == "branch" for site in traces[1]))
        io = [item["clause"] for item in traces[2] if item["op"] == "catch"]
        self.assertEqual(io, [IO.descriptor])
        interrupted = [item["clause"] for item in traces[3] if item["op"] == "catch"]
        self.assertEqual(interrupted, [INTERRUPTED.descriptor, None])
        self.assertEqual(traces[5][-1]["fault"]["identity"], "close")
        self.assertFalse(any(item.get("member", [None]*3)[1] == "close" for item in traces[4]))
        self.assertIn("does not model this read", rows[6]["detail"])

    def test_inconsistent_raw_control_is_an_oracle_setup_error(self):
        scenario = behavior(1, "acquire ready close return--1")
        wrong = replace(scenario, expected=("acquire", "return-7"))
        result, = self.run_fixture([wrong])
        self.assertEqual(result["status"], "SETUP_ERROR")
        self.assertEqual(result["observed"], list(scenario.expected))
        self.assertIn("authored scenario", result["detail"])

    def test_original_physical_identity_and_digest_are_required(self):
        scenario = behavior(0, "acquire ready read close return-7")
        cases = [
            (self.run_fixture([scenario], checksum="0" * 64), "pinned"),
            (self.run_fixture([scenario], member=OWNER + "->resource(I)I"), "authored member"),
        ]
        for rows, detail in cases:
            with self.subTest(detail=detail):
                self.assertEqual(rows[0]["status"], "SETUP_ERROR")
                self.assertIn(detail, rows[0]["detail"])
                self.assertEqual(rows[0]["trace"], [])

    def test_may_not_follow_a_nonterminating_guest_beyond_its_bound(self):
        scenario = Scenario("cyclic", (), lambda: ResponseFixture(0), ())
        program = Program(None, 0, (), "V", {0: Instruction(0, 0x28, (), 0)}, ())
        run = Execution(program, scenario)
        with self.assertRaisesRegex(Unavailable, "step bound"):
            run.run()
        self.assertEqual(len(run.trace), MAX_STEPS)

    def test_filled_array_rejects_invalid_component_before_allocation_hook(self):
        class Types:
            def descriptor(self, index):
                return "[Ljava/lang/Object;"

        class ArrayFixture(ResponseFixture):
            def allocate_array(self, descriptor, length):
                self.events.append("allocate")
                raise Raised(IO)

        scenario = Scenario("incompatible-component", (42,), lambda: ArrayFixture(0), ())
        instruction = Instruction(0, 0x1024, (0, 0))
        program = Program(Types(), 1, ("I",), "V", {0: instruction}, ())
        run = Execution(program, scenario)
        with self.assertRaisesRegex(Unavailable, "filled array operand"):
            run.run()
        self.assertEqual(run.model.events, [])

    def test_integer_arithmetic_decodes_operands_and_wraps(self):
        cases = [
            ("const", (0x0014, 0xabcd, 0x8000), (), 1, INT_MIN + 0xabcd),
            ("const/high16", (0x0015, 0xffff), (), 1, -65536),
            ("neg-int", (0x107b,), (INT_MIN,), 2, INT_MIN),
            ("not-int", (0x107c,), (INT_MIN,), 2, INT_MAX),
            ("sub-int", (0x0091, 0x0201), (INT_MIN, 1), 3, INT_MAX),
            ("sub-int/2addr", (0x10b1,), (9, 5), 2, 4),
            ("mul-int", (0x0092, 0x0201), (INT_MAX, 2), 3, -2),
            ("rsub-int/lit8", (0x00d9, 0xff01), (3,), 2, -4),
            ("rsub-int", (0x10d1, 0x8000), (-3,), 2, -32765),
            ("xor-int/2addr", (0x10b7,), (9, -1), 2, -10),
            ("xor-int/lit8", (0x00df, 0xff01), (INT_MAX,), 2, INT_MIN),
            ("or-int/lit16", (0x10d6, 0x8000), (1,), 2, -32767),
            ("and-int/lit8", (0x00dd, 0x0301), (-2,), 2, 2),
            ("add-int", (0x0090, 0x0201), (INT_MAX, 1), 3, INT_MIN),
            ("xor-int", (0x0097, 0x0201), (INT_MIN, -1), 3, INT_MAX),
            ("add-int/2addr", (0x10B0,), (INT_MIN, -1), 2, INT_MAX),
            ("mul-int/2addr", (0x10B2,), (1 << 30, 3), 2, -(1 << 30)),
            ("add-int/lit16", (0x10D0, 0x8000), (INT_MIN,), 2, 2147450880),
            ("mul-int/lit16", (0x10D2, 0x8000), (131073,), 2, -32768),
            ("add-int/lit8", (0x00D8, 0x8001), (INT_MIN,), 2, 2147483520),
            ("mul-int/lit8", (0x00DA, 0xFF01), (INT_MIN,), 2, INT_MIN),
        ]
        for name, encoded, arguments, registers, expected in cases:
            with self.subTest(op=name):
                words = (*encoded, 0x000F)  # return v0
                dex = SimpleNamespace(data=pack(f"<{len(words)}H", *words))
                decoded = decode_instructions(dex, 0, len(words))
                program = Program(dex, registers, ("I",) * len(arguments), "I", decoded, ())
                scenario = Scenario(name, arguments, lambda: ResponseFixture(0), ())
                execution = Execution(program, scenario)
                self.assertEqual(execution.run(), [{"pc": len(encoded), "op": "return", "value": expected}])

    def test_integer_arithmetic_abstains_on_unsupported_types_and_ops(self):
        cases = [
            (0x90, HANDLE.descriptor, HANDLE, "integer arithmetic requires"),
            (0x90, "Ljava/lang/String;", "text", "integer arithmetic requires"),
            (0x93, "I", 1, "unmodeled DEX opcode 0x93"),  # div-int
            (0x9B, "I", 1, "unmodeled DEX opcode 0x9b"),  # add-long
        ]
        for opcode, descriptor, argument, detail in cases:
            with self.subTest(opcode=opcode, descriptor=descriptor):
                program = Program(None, 2, ("I", descriptor), "I", {0: Instruction(0, opcode, (0x0100,))}, ())
                scenario = Scenario("unsupported", (0, argument), lambda: ResponseFixture(0), ())
                with self.assertRaisesRegex(Unavailable, detail):
                    Execution(program, scenario).run()

    def test_integer_arithmetic_drives_branch_fixture_effects(self):
        fixture = FIXTURE.parents[2] / "branches" / "quiet-condition-copies" / "classes.dex"
        owner = "Lfixture/QuietCopies;"
        member = owner + "->quiet(IIII)I"

        class QuietCopiesFixture(ResponseFixture):
            def call(self, member, receiver, arguments):
                if member == (owner, "seed", "(I)I") and receiver is None and arguments == (INT_MAX,):
                    self.events.append("seed")
                    return INT_MIN
                if member == (owner, "mark", "(I)V") and receiver is None:
                    self.events.append(f"mark-{arguments[0]}")
                    return None
                raise Unavailable(f"unmodeled call {member}")

        scenarios = [
            Scenario("unchanged", (INT_MAX, 0, 0, 0), lambda: QuietCopiesFixture(0),
                     ("seed", "mark-0", "mark-0", "mark-2147483647", "return-2147483647")),
            Scenario("wrapped", (INT_MAX, 1, 0, 0), lambda: QuietCopiesFixture(0),
                     ("seed", "mark-0", "mark-7", "mark-2147483647", "return--2147483642")),
        ]
        results = self.run_fixture(scenarios, member=member, fixture=fixture, original=member)
        self.assertEqual([row["status"] for row in results], ["PASS", "PASS"], results)

    def test_packed_switch_preserves_original_case_entry_fallthrough(self):
        fixture = FIXTURE.parents[2] / "branches" / "branch-switch-packed" / "classes.dex"
        member = "Lfixture/BranchSwitchPacked;->clustered(I)I"
        cases = [(10, 3), (11, 2), (12, 3), (INT_MIN, -1), (INT_MAX, -1)]
        scenarios = [behavior(key, f"return-{result}") for key, result in cases]
        rows = self.run_fixture(scenarios, member=member, fixture=fixture, original=member)
        self.assertEqual([row["status"] for row in rows], ["PASS"] * len(cases), rows)

    def test_sparse_switch_decodes_signed_keys_and_backward_offsets(self):
        decoded = decode_words((
            0x0e28, 0x4012, 0x000f, 0,    # goto switch, case INT_MIN, padding
            0x0200, 2,                   # sparse payload at pc 4
            0, 0x8000, 0xffff, 0x7fff,
            0xfff3, 0xffff, 5, 0,         # case offsets -13 and 5 from switch pc 14
            0x012c, 0xfff6, 0xffff,       # sparse-switch v1, payload offset -10
            0xf012, 0x000f,               # default returns -1
            0x7012, 0x000f,               # case INT_MAX returns 7
        ))
        self.assertNotIn(4, decoded)
        program = Program(None, 2, ("I",), "I", decoded, ())
        for key, target, result in ((INT_MIN, 1, 4), (INT_MAX, 19, 7), (0, 17, -1)):
            with self.subTest(key=key):
                trace = Execution(program, behavior(key, f"return-{result}")).run()
                self.assertEqual(trace[1], {"pc": 14, "op": "branch", "target": target})
                self.assertEqual(trace[-1]["value"], result)

    def test_switch_rejects_non_integer_selector(self):
        decoded = decode_words((0x002b, 4, 0, 0x000e, 0x0100, 0, 0, 0))
        program = Program(None, 1, (HANDLE.descriptor,), "V", decoded, ())
        scenario = Scenario("reference selector", (HANDLE,), lambda: ResponseFixture(0), ())
        with self.assertRaisesRegex(Unavailable, "switch requires a modeled 32-bit integer"):
            Execution(program, scenario).run()

    def test_switch_rejects_invalid_payloads_and_destinations(self):
        switch = (0x002b, 6, 0, 0xf012, 0x000f, 0)
        payload = (0x0100, 1, 1, 0, 3, 0)
        cases = [
            ("negative payload offset", (0x002b, 0xffff, 0xffff, *switch[3:], *payload), "switch payload"),
            ("offset to payload interior", (0x002b, 8, 0, *switch[3:], *payload), "switch payload"),
            ("unaligned payload", (0x002b, 5, 0, *switch[3:5], *payload), "unaligned switch payload"),
            ("truncated header", (*switch, 0x0100), "truncated switch payload"),
            ("truncated entries", (*switch, 0x0100, 0xffff), "truncated switch payload"),
            ("wrong payload kind", (*switch, 0x0200, *payload[1:]), "switch payload"),
            ("packed keys overflow", (*switch, 0x0100, 2, 0xffff, 0x7fff, 3, 0, 3, 0), "packed switch key"),
            ("unsorted sparse keys", (0x002c, *switch[1:], 0x0200, 2, 2, 0, 1, 0, 3, 0, 3, 0),
             "sparse switch keys"),
            ("duplicate sparse keys", (0x002c, *switch[1:], 0x0200, 2, 1, 0, 1, 0, 3, 0, 3, 0),
             "sparse switch keys"),
            ("case into instruction", (*switch, *payload[:4], 1, 0), "switch target"),
            ("case into payload", (*switch, *payload[:4], 6, 0), "switch target"),
            ("case past code", (*switch, *payload[:4], 40, 0), "switch target"),
            ("case into move-result", (*switch[:3], 0x000a, *switch[4:], *payload), "switch target"),
            ("default into payload", (0, 0x002b, 3, 0, 0x0100, 0, 0, 0), "switch target"),
            ("goto into payload", (0x0228, 0x000e, 0x0100, 0, 0, 0), "branch target"),
        ]
        for label, words, detail in cases:
            with self.subTest(label=label), self.assertRaisesRegex(ValueError, detail):
                decode_words(words)


if __name__ == "__main__":
    unittest.main()
