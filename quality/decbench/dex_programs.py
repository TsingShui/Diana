"""Closed program grammar for the DEX evolution experiment.

A recipe stores integers only. Edits address a node in preorder, and either
generate a compatible replacement from a second seed or simplify that node.
Archived data never supplies Java text, file names, helper code or commands.
"""

from dataclasses import dataclass, replace
from random import Random


MAX_SEED = (1 << 63) - 1
MAX_EDITS = 32
MAX_NODES = 160
STRESS_FAMILIES = (
    "fallthrough", "exits", "caught-loop", "cleanup-loop",
    "loop-switch", "nested-catch", "branches", "return-finally",
)
FAMILIES = ("nested", "successive", "early", "catch", "finally", "switch", "loop", "linear")


@dataclass(frozen=True)
class Node:
    kind: str
    template: str
    children: tuple = ()

    def text(self):
        return self.template.format(*(child.text() for child in self.children))

    def walk(self):
        yield self
        for child in self.children:
            yield from child.walk()

    def change(self, target, replacement):
        if self is target:
            return replacement
        return replace(self, children=tuple(child.change(target, replacement) for child in self.children))

    def reductions(self):
        choices = [child for child in self.children if child.kind == self.kind]
        if self.kind == "expr":
            choices.extend(Node("expr", item) for item in ("0", "x", "y"))
        elif self.kind == "statement":
            choices.append(Node("statement", ""))
        return [choice for choice in choices if len(choice.text()) < len(self.text())]


def expr(template, *children):
    return Node("expr", template, children)


def statement(template, *children):
    return Node("statement", template, children)


class Generator:
    def __init__(self, seed):
        self.choose = Random(seed).choice
        self.site = 0

    def variable(self):
        return self.choose("xyz")

    def atom(self):
        return expr(self.choose(("x", "y", "z", "x", "y", "z", "3", "-1", "1", "0")))

    def mark(self, value):
        self.site += 1
        return expr("Tap.at(" + str(self.site) + ", {})", value)

    def expression(self, depth):
        form = self.choose(range(6 if depth else 2))
        if form == 0:
            return self.atom()
        if form == 1:
            return self.mark(self.atom())
        if form in (2, 3):
            left = self.expression(depth - 1)
            operator = self.choose("+^-*")
            return expr("({} " + operator + " {})", left, self.expression(depth - 1))
        if form == 4:
            return self.mark(self.expression(depth - 1))
        return expr("({} ? {} : {})", self.condition(0), self.expression(depth - 1), self.expression(depth - 1))

    def condition(self, depth):
        left = self.choose((expr(self.variable()), expr(self.variable()), self.expression(0)))
        test = Node("condition", "{} " + self.choose(("<", ">", "==", "!=", "<=", ">=")) + " {}",
                    (left, self.atom()))
        if not depth:
            return test
        return Node("condition", "({} " + self.choose(("&&", "||")) + " {})",
                    (test, self.condition(depth - 1)))

    def assignment(self):
        return statement(self.variable() + " " + self.choose(("=", "+=", "-=", "^=")) + " {};",
                         self.expression(self.choose((0, 1, 2))))

    def block(self, depth):
        if not depth:
            return self.assignment()
        condition = self.condition(self.choose((0, 0, 1)))
        yes = self.block(depth - 1)
        no = self.choose((None, self.assignment(), self.block(0)))
        if no is None:
            return statement("if ({}) {{ {} }}", condition, yes)
        return statement("if ({}) {{ {} }} else {{ {} }}", condition, yes, no)

    def initial(self):
        # Keep the initializer separate from ordinary expressions. A later
        # mutation cannot introduce a read of the yet uninitialized local.
        seed = self.choose(("x", "y", "x ^ y", "x + 2", self.expression(0).text().replace("z", "y")))
        return Node("initial", seed)

    def result(self):
        return self.choose((expr("x + y + z"), expr("x * 21 + y * 2 + z"), expr("(z ^ x) - y"),
                            self.expression(2), expr("{} + {}", self.mark(expr(self.variable())),
                                                     self.mark(expr(self.variable())))))

    def program(self, family):
        initial = self.initial()
        result = self.result()
        if family == "nested":
            body = statement("{} {}", self.block(2), self.block(1))
        elif family == "successive":
            body = statement("{} {} {}", self.block(1), self.assignment(), self.block(1))
        elif family == "early":
            body = statement("if ({}) {{ {} return {}; }} {}", self.condition(1),
                             self.block(1), self.expression(2), self.assignment())
        elif family == "catch":
            body = statement("try {{ {} {} }} catch (IllegalArgumentException e) {{ {} }}",
                             self.block(1), self.assignment(), self.assignment())
        elif family == "finally":
            body, cleanup = self.block(1), self.assignment()
            last = self.mark(expr(self.variable()))
            return Node("method", "int z = {}; try {{ {} return {}; }} finally {{ {} " + last.text() + "; }}",
                        (initial, body, result, cleanup))
        elif family == "switch":
            body = statement("switch (" + self.variable() + " & 3) {{ case 0: {} break; "
                             "case 1: {} break; default: {} }}", self.assignment(), self.block(1), self.assignment())
        elif family == "loop":
            body = statement("for (int j = 0; j < 3; j++) {{ {} {} }}", self.block(1), self.assignment())
        else:
            body = statement("{} {} {}", self.assignment(), self.assignment(), self.assignment())
        return Node("method", "int z = {}; {} return {};", (initial, body, result))

    def stress_program(self, family):
        """Exercise shared exits, handler state and the order of abrupt cleanups."""
        initial = self.initial()
        result = self.result()
        first, second, third = self.assignment(), self.assignment(), self.assignment()
        test, compound = self.condition(0), self.condition(1)
        selector = self.variable()
        branch = self.block(1)
        record = self.mark(expr(self.variable())).text()
        if family == "fallthrough":
            body = statement("switch (" + selector + " & 3) {{ case 0: {} case 1: {} if ({}) break; "
                             "case 2: {} default: {} }}", first, second, compound, third, branch)
        elif family == "exits":
            body = statement("for (int j = 0; j < 3; j++) {{ {} if ({}) {{ {} continue; }} {} "
                             "if ({}) break; {} }}", first, test, second, third, compound, branch)
        elif family == "caught-loop":
            body = statement("for (int j = 0; j < 3; j++) {{ try {{ {} {} }} "
                             "catch (IllegalArgumentException e) {{ {} }} {} }}", first, branch, second, third)
        elif family == "cleanup-loop":
            body = statement("try {{ for (int j = 0; j < 3; j++) {{ {} if ({}) break; {} }} }} "
                             "finally {{ {} " + record + "; }}", branch, test, first, second)
        elif family == "loop-switch":
            body = statement("for (int j = 0; j < 3; j++) {{ switch (" + selector + " & 3) {{ "
                             "case 0: {} break; case 1: {} continue; default: {} }} {} }}", first, second, branch, third)
        elif family == "nested-catch":
            body = statement("try {{ {} try {{ {} {} }} finally {{ {} " + record + "; }} }} "
                             "catch (IllegalArgumentException e) {{ {} }}", first, second, branch, third, self.assignment())
        elif family == "branches":
            body = statement("if ({}) {{ {} if ({}) {{ {} }} else {{ {} }} }} else {{ {} }} {}",
                             compound, first, test, second, third, branch, self.block(1))
        else:
            return Node("method", "int z = {}; try {{ {} if ({}) return {}; {} return {}; }} "
                        "finally {{ {} " + record + "; }}",
                        (initial, first, compound, self.expression(1), branch, result, third))
        return Node("method", "int z = {}; {} return {};", (initial, body, result))

    def fragment(self, kind):
        return {
            "initial": self.initial, "condition": lambda: self.condition(1),
            "statement": lambda: self.block(1), "expr": lambda: self.expression(2),
        }[kind]()


@dataclass(frozen=True)
class Recipe:
    seed: int
    edits: tuple = ()
    stress: bool = False

    @property
    def family(self):
        families = STRESS_FAMILIES if self.stress else FAMILIES
        return families[self.seed % len(families)]

    def edit(self, index, choice):
        return replace(self, edits=(*self.edits, (index, choice)))

    def build(self):
        if type(self.seed) is not int or not 0 <= self.seed <= MAX_SEED or len(self.edits) > MAX_EDITS:
            raise ValueError("out-of-range DEX recipe")
        generator = Generator(self.seed)
        root = generator.stress_program(self.family) if self.stress else generator.program(self.family)
        for index, choice in self.edits:
            nodes = list(root.walk())
            if (type(index) is not int or not 0 < index < len(nodes) or type(choice) is not int
                    or not -MAX_NODES <= choice <= MAX_SEED):
                raise ValueError("invalid DEX mutation")
            target = nodes[index]
            if choice < 0:
                reductions = target.reductions()
                if -choice > len(reductions):
                    raise ValueError("invalid DEX simplification")
                new = reductions[-choice - 1]
            else:
                new = Generator(choice).fragment(target.kind)
            root = root.change(target, new)
            if sum(1 for _ in root.walk()) > MAX_NODES:
                raise ValueError("oversized DEX recipe")
        return root

    def mutate(self, rng):
        size = sum(1 for _ in self.build().walk())
        return self.edit(rng.randrange(1, size), rng.randrange(MAX_SEED))

    def reductions(self):
        if len(self.edits) < MAX_EDITS:
            for index, node in enumerate(self.build().walk()):
                for option, _ in enumerate(node.reductions(), 1):
                    yield self.edit(index, -option)

    def pack(self):
        data = [self.seed, [list(edit) for edit in self.edits]]
        return [*data, 1] if self.stress else data

    @classmethod
    def unpack(cls, data):
        if (not isinstance(data, list) or len(data) not in (2, 3) or not isinstance(data[1], list)
                or (len(data) == 3 and (type(data[2]) is not int or data[2] != 1))
                or len(data[1]) > MAX_EDITS
                or any(not isinstance(edit, list) or len(edit) != 2 for edit in data[1])):
            raise ValueError("invalid DEX recipe")
        recipe = cls(data[0], tuple(map(tuple, data[1])), len(data) == 3 and data[2] == 1)
        recipe.build()
        return recipe
