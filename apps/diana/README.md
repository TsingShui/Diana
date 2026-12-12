# Diana CLI

Diana is the native command-line front end of the
[Diana engine](../../crates/diana-decomp/README.md). `get-class` and `get-method`
deliver Java-like text recovered from original P0/P1 facts by the active backend.
The binary is `diana` (`diana.exe` on Windows). CLI binary releases use
`diana-v<version>` tags and are available from
[GitHub Releases](https://github.com/TsingShui/Diana/releases). Cargo installation
builds from Git or a local checkout; the crate is not published to crates.io.

This package owns input mapping, APK/ZIP access, selection,
command routing and file publication. Decompilation uses only the analyzed input;
external classpaths, declarations and runtimes are not required.

## Commands

```text
get-class   Decompile one class
get-method  Decompile one DEX or JVM method
bytecode    Show the original instructions of one JVM method
outline-class   Show class members and structured method outlines
outline-method  Show one method outline, with optional call expansion
trace-return    Trace possible return sources in an APK or DEX
trace-argument  Trace an argument or receiver at one or more DEX invokes
frida-hook  Generate a passive Frida Java agent or list candidate methods
entries     List physical archive entries
diff        Compare methods in two DEX or two JVM inputs
export      Export Java-like sources and archive resources to a new directory
extract     Extract one physical entry
strings     List original string values
xref        Find references, hierarchy and method relationships
resources   List resource IDs, configurations and values
manifest    Display the Android or JAR manifest
classes     List class definitions
tree        Show the code package hierarchy
fields      List defined fields
methods     List defined methods
skill       Print the Diana Agent Skill, or install it with -i
help        Print help for a command
```

Single-result analysis commands accept `--format text|json` and `-o <file>`. Extraction always writes
the requested payload to `-o`, with no stdout result. Index queries return every
match. `classes`, `fields`, `methods`, `strings` and `xref` show at most 50 rows
by default and report truncation; `--no-limit` returns every row, which reaches
several MB on a large APK. An empty match is a normal empty result.
Fuzzy searches rank matches across all input images before presentation. Fuzzy
is the default for filtered searches and xref; unfiltered lists and the other
matching modes retain completion order.

On APK inputs, code queries read `classes.dex` and `classes<N>.dex` at the
archive root. Use `entries` and `extract` to locate and read DEX files stored
elsewhere in the archive. Code queries also accept standalone DEX files.

| Command | Presentation |
|---|---|
| `entries` | `name, compressed_size, uncompressed_size, compression` |
| `classes` | `at, descriptor` |
| `fields`, `methods` | `at, member` |
| `tree` | Package hierarchy and subtree definition counts; optional class leaves |
| `strings` | `at, value` |
| `xref` | `context, match, use` |
| `resources` | `context, id, name, config, value` |
| `manifest` | XML, or JSON with `status, xml, warnings` |
| `get-class`, `get-method` | Recovered Java-like text for DEX and JVM inputs, or JSON schema 5 |
| `bytecode` | JVM instructions, operands, byte offsets and exception table |
| `outline-class`, `outline-method` | Declaration and call outlines. DEX JSON schema 2, JVM JSON schema 1. |
| `trace-return`, `trace-argument` | DEX value sources as text, JSON schema 1 or standalone HTML |
| `extract` | One output file |

`classes` supports `--filter`, `--extends`, `--implements`, `--subinterface`
and `--kind`. Hierarchy filters inspect direct original superclass/interface
edges. `fields` and `methods` accept `--class` as an exact descriptor or dotted name.

`classes`, `methods`, `fields`, `strings`, `resources` and `xref` share four matching modes:

| Mode | Selection |
|---|---|
| Default, or `--fuzzy` | Case-insensitive ordered subsequence through `nucleo-matcher` |
| `--substring` | Case-insensitive contiguous substring |
| `--regex` | Case-insensitive Rust regular expression |
| `--exact` | Complete, case-sensitive UTF-16 value equality |

Mode switches are mutually exclusive. List commands require `--filter` when a
mode switch is supplied. Classes match descriptors, methods/fields match names,
and strings match values. Substring and fuzzy modes treat metacharacters and
spaces literally; no fzf operator syntax is parsed. Fuzzy relevance is the nucleo
score divided by candidate scalar length, favoring compact matches. Ties use raw
score, shorter candidate length, then original coordinates.
Other modes retain arrival order. Ranking retains every match, so weak matches
remain available after the stronger results. Fuzzy presentation waits for the
complete scan and buffers the matched rows with fallible allocation.

```sh
diana methods app.apk --filter oncrt
diana methods app.apk --filter onCreate --substring
diana methods app.apk --filter onCreate --exact
```

Add `--regex` to interpret `--filter` as a Rust regular expression:

```sh
diana methods app.apk --filter '^on(Create|Resume)$' --regex
diana fields app.apk --filter '^(s?instance)$' --regex
diana strings app.apk --filter 'https?://' --regex --format json
diana classes app.apk --filter '^Lcom/example/' --regex
```

Regex also defaults to case-insensitive matching; inline `(?-i)` enables case
sensitivity. Regex patterns search within semantic text, not locators or printed
escape sequences; use `^` and `$` for whole-value matching.

Fuzzy and regex matching use the existing UTF-8 view where available. Other
MUTF-8 values are decoded to Unicode text, combining surrogate pairs and replacing
unpaired surrogates with U+FFFD for matching only. Fuzzy matching uses simple
Unicode case folding without accent normalization. Published original values and
identities do not change. Matcher representation limits produce explicit errors,
never truncated input or an empty successful result.
Rust regex syntax supports groups, alternatives, repetition and Unicode classes,
but not look-around or backreferences. Patterns compile before input scanning;
invalid syntax exits 2 without publishing output.

Query `--jobs` bounds concurrent physical DEX roots; its default is the available
CPU count, capped by the number of roots. Workers claim roots dynamically, with
larger query roots started first. Logical headers within a root retain their own
identities. `get-class --jobs` instead sets Engine's
method worker count; its default is one. Explicit job counts must be positive.

## JVM archives and class files

`classes`, `tree`, `fields`, `methods`, `strings`, `xref`, `bytecode`,
`outline-class`, `outline-method`, `get-class`, `get-method`, `diff` and
`export` accept JAR inputs and standalone class files. A class descriptor
comes from the original `this_class` reference. ZIP entry names identify
physical records. The scan follows Minecraft bundler catalogs, Fabric
declarations, Spring Boot libraries and WAR libraries. JARs can use ZIP64.
In an archive containing root DEX files, shared commands use the APK view.

```sh
diana classes client.jar --filter Entity
diana methods client.jar --class net.minecraft.world.entity.Entity --jobs 16
diana xref client.jar method 'Lnet/minecraft/world/entity/Entity;->getId()I' --exact
diana get-class client.jar net.minecraft.world.entity.Entity -o Entity.java
diana get-method client.jar 'Lnet/minecraft/world/entity/Entity;->getId()I'
diana outline-class client.jar net.minecraft.world.entity.Entity --call-depth 1
```

JVM coordinates use zero-based physical archive entries and original member
ordinals. A `j4:m2` coordinate identifies method two of class entry four,
`j6/j4:m2` identifies the method in a nested archive, and `j0` identifies a
standalone class. A string coordinate uses its original one-based constant pool
index. JVM `strings` lists `CONSTANT_String` literals.

JVM `get-class` also accepts a unique class descriptor or dotted class name.
JVM `get-method` also accepts a complete `Lowner;->name(args)return` reference
whose owner is unique. Use the physical locator when the input has several
definitions of the same class. Physical retrieval reads the selected archive
chain and class. Class retrieval includes fields and methods in declaration
order, and method retrieval analyzes the selected body. The Java renderer
uses original JVM signatures and parameter names when the class provides them.
An unavailable operation can appear as `<unavailable>(...)` with its original
byte offset and readable operands. Retrieval publishes available source and
its diagnostics before returning exit status 1 for incomplete recovery.

JVM `xref` reports direct declaration relations and references. It supports
method caller expansion with `--transitive`, inherited declarations with
`--relation`, and recursive hierarchy queries. Code hits include
`offset_byte`. Resource references identify original string literals
matching archive entry paths. Known bootstrap references appear with their
call sites. Outlines show exact declarations and input-side dispatch
candidates, and mark unresolved runtime choices.

A malformed class or method can produce a local issue while independent
entries remain queryable. A declaration table with incomplete coverage exits
1 after publishing its rows and issues.

### Explicit JVM projects

Save a descriptor such as `game.diana-jvm.json` beside its archives.

```json
{
  "archives": ["client.jar", "libraries/helper.jar"],
  "java_version": 21
}
```

Pass the descriptor where a JVM analysis command accepts input. Each archive
names a portable relative path inside the descriptor's directory. The first
input uses `jN`, and later artifacts use coordinates such as `a1/jN:m2`. A
missing or damaged artifact retains its ordinal and can produce a local issue.

With no `java_version`, the physical view retains every original definition.
With a target release, each declared multi-release archive contributes its
highest eligible version for a logical class path. Explicit physical
coordinates can still inspect an excluded original class. Multiple
definitions at the selected version remain distinct.

`entries` lists original project entries. `resources` lists non-class file
entries across the archive chain. Use `extract --at` with such a coordinate
to copy original bytes.

```sh
diana resources game.diana-jvm.json --filter sound
diana extract game.diana-jvm.json a1/j12 --at -o sound.ogg
```

## Comparing two versions

```sh
diana diff old.apk new.apk
diana diff old.dex new.dex --format json -o changes.json --jobs 4
diana diff old.jar new.jar --format json --jobs 16
```

`diff OLD NEW` compares methods from two DEX inputs or two JVM inputs.
APK analysis covers root DEX images. JVM comparisons cover the selected
archive or project definitions and use checked class and bytecode facts.
Each method location includes its original signature and an `at` locator.
Pass an old locator to `get-method` on the old input and a new locator to
`get-method` on the new input.

Text and JSON carry the full comparison. JSON schema 1 includes the input
labels, method counts, candidate-pair count, matched pairs with their evidence
and changes, unresolved groups, matching fragments and local issues. Change
sites use the respective method's original offsets. DEX uses code units.
JVM comparisons label `offset_unit` as `byte` and compare resolved operand
contents and ordered bootstrap and exception facts across physical layouts.
The evidence list identifies what supported a pairing, such as normalized
instructions, a rare reference, a paired owner or paired callers and callees.
An original signature can contribute evidence. Independently paired structure
and references can establish a correspondence after renaming or relocation.
A change to parameter shape requires both body evidence and a paired caller.

Read `unchanged` and `changed` as comparisons of the inspected method facts.
The old and new signatures remain visible when the normalized bodies agree.
Instruction comparisons retain constants, argument order, branch destinations
and ordered exception handlers. Different bytecode for equivalent source can
still appear as a change.
`unknown` retains any observed changes alongside local issues.
An unmatched method has no established counterpart. An ambiguous group retains
potential counterparts on both sides. An unavailable group includes a method
or inventory whose inspection stopped. A fragment records an instruction range
from an unmatched old method that corresponds to a range in a new caller.
When the surrounding calls and the fragment both correspond, this evidence
can pair the enclosing methods across a static inline. Optimizer outlining
can separate the instructions into several methods and leave the fragment
relationship unresolved. JVM inline evidence covers checked same-class static
helpers with straight-line bodies and confirmed parameter origins.

Ordinary differences exit 0. A comparison with local read issues publishes the
available result and exits 1.
An output file can replace an existing regular file when it is distinct from
both inputs.

## Directory export

```sh
diana export app.apk -o project
diana export classes.dex -o project-dex --jobs 4
diana export server.jar -o project-jvm --jobs 16
```

Use a new output directory under an existing parent. Each class definition
gets a Java-like file under `sources/`, following its original package. Member
classes get their own files. Definitions whose paths collide or cannot be
represented portably use `source-definitions/` with their original coordinates
and UTF-16 descriptor recorded in `export-report.jsonl`.

For an APK, `resources/` preserves the contents and paths of non-root-DEX
entries, including `res/`, `assets/`, `lib/<abi>/` and `resources.arsc`.
A readable presentation of the selected manifest is written to
`AndroidManifest.xml` when decoding succeeds. Its original bytes remain in
`resources/` or the reported alternate path. Unsafe or conflicting entry names
use `resource-entries/<physical index>`.

For a JAR, `resources/` preserves non-class entries, including
`META-INF/MANIFEST.MF`, native libraries, assets, and original nested JAR bytes.
Resources from a nested archive are also copied under `archive-resources/`
with a directory named for that archive's physical location. A declared JVM
definition receives a source file through the same recovery as `get-class`.
Versioned definitions in a physical inventory use `source-definitions/`;
their entries and fallback paths appear in the report. The `manifest` command
prints the primary JAR manifest. The `resources` command lists original
resource entry names and physical locations.

Export processes one DEX image at a time. A JVM export claims independent
class definitions in the same pool used for their method work. `--jobs N` sets
the worker limit. Workers deliver the recovered file before claiming another
class.
The default uses the available CPU count up to 16 workers. Lower values
limit the number of classes and methods being analyzed concurrently.
When a class, method or entry has a recovery issue, the CLI publishes the
available output, records the issue in `export-report.jsonl` and exits 1.
A write failure leaves the destination unpublished. An existing destination
is refused.

## Agent Skill

`diana skill` writes the embedded `SKILL.md` to stdout without an input file.
Install it to the user-level Agent Skills directory with:

```sh
diana skill -i
```

`-i` (or `--install`) creates `~/.agents/skills/diana/SKILL.md` and reports the
path on stderr. The home directory comes from `HOME` on Unix and `USERPROFILE`
on Windows; it must be an absolute path. Installation refuses an existing file,
symlink or directory at the destination and leaves it unchanged.

## Package tree

```sh
diana tree app.apk
diana tree app.apk --prefix com.example -L 2
diana tree classes.dex --classes --format json -o tree.json
```

`tree` consumes the ordinary class query, without reading method bodies.
`--prefix` selects an exact root package in dotted or slash-separated form;
matching respects package boundaries. Without it, `.` represents the input root,
including classes in the default package. An unmatched root has zero definitions.

`-L/--level` selects a positive package depth relative to that root.
`--classes` includes classes in visible packages; class leaves do not consume
package depth. Counts include descendant definitions beyond the visible depth.
Equal class names in different DEX entries remain separate leaves, each with a
canonical `get-class` locator. Dollar signs remain part of the original class name.

Text and JSON present the same selected hierarchy. JSON schema 1 contains
`complete`, `issue` and `tree`: `tree.root` indexes the flat `tree.packages`
arena. Each package carries `parent`, `children`, its display `name`, original
`name_units`, subtree `class_count`, and optional `classes`. Leaves carry
`name`, `at` and original `descriptor_units`. Child indexes avoid recursive
input-derived nesting. A scan failure retains recovered nodes, marks the tree
incomplete in both formats, and exits nonzero. Package/class siblings are not
alphabetically sorted. File output uses the ordinary atomic publisher.

## Class and method outlines

```sh
diana outline-class app.apk 'com.example.Worker'
diana outline-method app.apk 'Lcom/example/Worker;->run()V' --call-depth 2
diana outline-class classes.dex 'com.example.Worker' --expand-all --format json -o outline.json
diana outline-method client.jar 'j4:m2' --format json
```

These commands accept the same selectors as `get-class` and `get-method`.
Copy an original class or method coordinate from `classes` or `methods` when
several definitions match.

The default shows the selected method or class members. Add `--call-depth N`
to follow up to N levels of callees. Use `--expand-all` to follow every
available linked definition. These options are mutually exclusive. Callee
links identify original calls and their resolution in the supplied input.
External, ambiguous and dynamic targets can remain unresolved.

With `--format json`, both formats return `schema_version` and `command`
alongside the following top-level fields.

| Input | Schema | Outline fields |
| --- | --- | --- |
| APK or DEX | 2 | `root` is the index of the root in `nodes`. Each node has `parent`, `kind` and `text`, plus `at` where a locator is available. `issues` describes local gaps. |
| JVM | 1 | `root` is the original class or method locator. `members` lists declarations and `calls` records caller, byte offset, target and resolution. `issues` describes local gaps. |

Check `issues` and the exit status when consuming an outline. Local failures
can return status 1 after delivering available results.

## Value sources in APKs and DEX files

### Return value sources

`trace-return` follows the operands of each reachable return in an APK or
standalone DEX. Use a coordinate from `methods` or a complete method reference.

```sh
diana trace-return app.apk 'e0:l0:c123:m45' --call-depth 2
diana trace-return quality/fixtures/generics/nested-call-inference/classes.dex \
  'Lfixture/NestedCalls;->routed(ZLjava/util/List;Ljava/util/List;)Ljava/util/List;' \
  --format json -o trace.json
```

In the second example, `keepAfter` returns its second argument. Its first
argument is evaluated but contributes no operand to the returned value.
Following the second argument through `id` leads to `parameter[1]` of
`routed`. Parameter numbers start at zero and exclude the receiver. A long
or double occupies one parameter.

### Call arguments and receivers

Select the **caller** first. List the reachable invokes for their exact
references, offsets, receiver presence and argument counts. Then select
one argument or the receiver. The target can return void.

```sh
dex=quality/fixtures/branches/guard-prefix/classes.dex
caller='LGuardPrefix;->evaluate(II)I'
diana trace-argument "$dex" "$caller" --list
diana trace-argument "$dex" "$caller" --pc 0xf --argument 1 --conditions
diana trace-argument "$dex" "$caller" --callee 'LGuardPrefix;->mark(II)I' \
  --argument 1 --conditions --format html -o trace.html
```

The call at `0xf` receives either the original second parameter or that
word plus three. The result of the call at `0x1` controls the choice.
The last command selects all three calls to the exact method. Use
`--receiver` in place of `--argument N` for an instance call.

`--pc` accepts a decimal number or hexadecimal with a `0x` prefix, in
code units from the start of the selected method. A complete `--callee`
reference includes the original owner and full prototype, even if source
syntax uses a subclass receiver. For `invoke-custom` and
`invoke-polymorphic`, select a PC. The call-site prototype determines
the inputs. A custom bootstrap is labeled separately. The
[multidex example](../../quality/fixtures/composite/argument-flow/)
follows a void call's argument through a helper in a second DEX.

### Reading a trace

Each `method` node represents one invocation context. A `merge` lists
possible incoming values. A `link` refers to a shared or loop-carried value
in that context. A label such as `[#4 +0x10]` identifies the method node and
DEX code-unit offset. Numeric literals show the IR integer or bit pattern.
An `allocation` identifies the original creation point. Its
`initialization` children show possible constructors and their argument
sources. When selecting a constructor's own receiver, its arguments are
still independent of that uninitialized identity. Field and array reads
identify the read and its operands. The query does not search for heap
writes or enumerate every effect.

`--conditions` adds the operands of required control edges for returns,
selected invokes, constructor choices and incoming merge values. An
`incoming` child identifies the predecessor edge of one value. A
`condition` may give a comparison, switch key, default or exception edge.
The comparison is written for the selected exit. For example, the false
edge of a greater-than test uses less-than-or-equal. Block IDs belong to
one normalized method graph. A shared guard links to its first occurrence.
These facts describe necessary edges on the control paths that reach the
site. They do not establish feasibility, order independent paths or report
every possible reason an exception could occur.

Diana expands static and direct calls with a unique matching declaration
on the named owner. The default call depth is 3, with a range of 0 through
8. Zero keeps the trace within the selected method. A `boundary` explains
where expansion stops, including dynamic dispatch, missing code, recursion,
ambiguous owners and the 64-body budget. Children marked `input` provide
call context only. The implementation may ignore these inputs.

### Formats and limits

`--format html -o trace.html` creates a self-contained, offline viewer.
Use a browser with JavaScript enabled. Search by label, locator, node ID or
offset and filter by type to keep matching nodes and their ancestors. Follow
links or click a frame to inspect the original location. Use the browser's
back button to retrace those jumps. Only indentation and the path preview
are shortened for deep trees. The file embeds the full published JSON,
including visible input strings and original identifiers.

JSON schema 1 contains `command`, `schema_version`, `call_depth`, `nodes`
and `issues`. Optional `conditions` and `list` are true when requested.
An argument `selection` records either `pc` or `callee` and a zero-based
`argument` or null for the receiver. Node IDs are array indexes starting with root 0. Each node
carries `parent`, `frame`, `kind`, `text`, `pc` and `link`. The frame points
to a method node with a reusable `at` coordinate. Following a formal parameter
back to its caller can change the frame. A missing parent, PC or link is null.
A checked `layout` reports `receiver` and `arguments` on sites and
initializations. An `edge` records `from`, `to`, `kind` and a switch
`case` where applicable.

String previews mark truncation after 128 UTF-16 units. The trace stops
at 4,096 nodes or a 1 MiB label budget. The optional condition walk
allows 65,536 block and predecessor visits. A trace limit or local analysis
failure publishes available evidence with issues and exits 1. Ordinary
call boundaries can appear in successful results.

## Frida Java observation

Use `frida-hook` with an APK or standalone DEX. Use `--list` with a class
selector to see each original method's `at`, kind, signature and eligibility.
Generate an agent with one or more method coordinates or complete method
references from the same original class.

```sh
diana frida-hook app.apk com.example.Worker --list
diana frida-hook app.apk 'e0:l0:c12:m34' 'e0:l0:c12:m35' -o hook.js
```

Use the coordinates from your own listing. Supported targets have an ordinary
DEX method body and a unique name and parameter list. Constructors, class
initializers, native, abstract and bridge methods, and names reserved by the
Frida Java bridge appear with an exclusion reason.

The generated module includes `import Java from 'frida-java-bridge'`. Bundle
it in a Frida 17+ agent project with `frida-java-bridge` installed. In a project
with `frida-compile` available, run:

```sh
frida-compile hook.js -o hook.bundle.js
```

After loading the bundle, call `installDianaHooks()` when the app reaches the
relevant screen or operation. To select an already identified loader, call
`installDianaHooks(loader)` with its Java wrapper. Loading the bundle alone
leaves the target untouched.

The installer checks for a loaded class name before obtaining one class wrapper
for the batch. The name check is process-wide. A loaded name does not establish
the defining loader or guarantee safe initialization. The agent reports
`use-class`, `resolve-method` and `install-hook` stages and handles JavaScript
installation failures per method after class lookup. Compare the last stage
with device logs if ART terminates the process.

Each installed method emits its original coordinate and signature on entry.
The saved overload receives the original arguments once and preserves the
return value or exception.

## Original identity and selection

```text
class-at  = e<entry>:l<logical>:c<class-def>::<descriptor>
method-at = e<entry>:l<logical>:c<class-def>:m<method-id>::<owner>-><name><proto>
field-at  = e<entry>:l<logical>:c<class-def>:f<field-id>::<owner>-><name>:<type>
string-at = e<entry>:l<logical>:s<string-id>
```

`e` is the physical ZIP central-directory record index. A bare DEX uses `e0`.
`l` is the original header-chain ordinal within that physical container: zero
for an ordinary DEX, potentially several ordinals for DEX 041. `c`, `m`, `f`
and `s` are original table indices. Engine's request-local `DexId` is a separate
coordinate; it is not a physical entry or logical-header ordinal. A canonical
locator used by `get-class` or `get-method` opens only its physical root.
Unrelated DEX payloads are not decompressed or required to be readable for that
retrieval. An unqualified class name searches all roots to establish a unique match.

`get-class` accepts a class-at, descriptor or dotted class name. `get-method`
accepts a method-at or the complete `Lowner;->name(args)return` reference.
Use locators printed by `classes` and `methods`, shell-quoting dollar signs,
spaces and arrows. An ambiguous class or method reference is not guessed.

Class locators must agree with the original descriptor. Method locators
identify an original definition and its full prototype. Check diagnostics and
coverage before concluding that a definition is absent.

Class retrieval analyzes all known original members. Single-method retrieval
analyzes the selected method.

`xref` takes `string`, `type`, `method`, `field`, `impl`, `extend` or `resource`. Names and
values use the same default ranked fuzzy matching and explicit mode switches as
`--filter`. Literal type/owner patterns accept dotted fragments, converted to
slash-separated descriptor fragments. Method/field patterns accept a bare name,
`owner->name`, or `owner->` for every member of matching owners. In substring and
fuzzy modes, an optional method prototype or field type is exact.

In regex mode, owner and member expressions are compiled separately; owner regexes
operate on original descriptors without dotted-name conversion. Parentheses and
colons in member regexes are syntax, not signature separators. Use exact mode or
a coordinate to constrain the complete member signature.

```sh
diana xref app.apk method oncrt
diana xref app.apk method 'example.Activity->onCreate' --substring
diana xref app.apk method '^on(Create|Resume)$' --regex
diana xref app.apk field 'example.Config->'
diana xref app.apk impl Runnable
diana xref app.apk extend activity
diana xref app.apk string 'https://example.invalid/' --exact
```

A canonical coordinate resolves and validates the selected original value, then
searches all input images by that complete value. Class coordinates select type
or hierarchy targets; method/field coordinates also check definition membership
and the complete original signature. String coordinates select an exact pool
value. `--exact` accepts an exact string, complete type or complete member reference
without requiring a target definition. For `string --exact`, coordinate-shaped
text is a literal string value.

`impl` reads direct interface-list references, including interfaces extending
interfaces. Its `use` is `implements` or `extends-interface`. `extend` reads the
direct superclass reference and reports `extends`. Hierarchy rows carry class
coordinates, with no invented method or code-unit offset. These queries read
only checked declarations, not method bodies. Add `--recursive` for indirect
relationships across input DEX images. Indirect rows retain a depth and `via`
witness; missing, ambiguous or cyclic declaration paths are explicit Unknown
issues, not evidence that no relationship exists. Method queries support `--transitive N` for that many upstream caller
levels, with exact method identities after the initial query match. Fuzzy caller
expansion carries the best originating relevance for each frontier method;
owner/name scores are combined when both are fuzzy. Coordinate targets remain
exact and unranked regardless of a fuzzy switch.

`--class` restricts the referencing class by exact descriptor or dotted name.
Operand queries do not require the target to have a definition in the input.
A local reader failure retains independently recovered rows and continues at the
smallest reliably located scope. A bad code item does not stop sibling methods,
classes or physical DEX roots; a damaged instruction suffix does not erase its
already decoded reference prefix. The
`context` locator retains physical entry and logical DEX identity, so xref rows
omit the redundant entry-name column.

`xref` defaults to `--limit 50`. The limit applies to the total displayed rows
across all requested caller depths, identically in text and JSON. `--limit N`
overrides it; `--no-limit` removes the limit. The existing `--limit 0` spelling
also returns all rows. Explicit `--limit` and `--no-limit` cannot be combined.
Fuzzy queries rank all matches by length-normalized relevance, raw score and
candidate length, then caller depth and original coordinates, before applying
the display limit. Other modes select
rows in arrival order. All requested depths are scanned before display selection,
so hidden rows still contribute to the caller frontier and total count.

Only when the total exceeds the current limit, text starts with:

```text
//Diana Warn: Too much results, only show top 50 , use --no-limit or --limit N
```

The number in this warning follows the effective limit. JSON remains a valid
document: xref schema 3 carries the same warning in `warnings`, alongside
`complete`, `total`, `recovered_total`, `shown`, `truncated` and `issues`. A complete
scan has an exact `total`; an incomplete scan has `total: null` and reports only
its recovered count. Issues retain original scopes, failure kinds/reasons and
available byte ranges. Display truncation and incomplete coverage are distinct. A limit does not change original reference
identities, and unlimited output has no truncation warning.

## Declaration and dynamic references

Type xref includes field types, method parameters/returns, superclass/interface
references, annotation descriptors and metadata values, as well as instruction
operands and member-signature types. String/member searches include their original
annotation/static-preparation references. Declaration rows use class, field or
method coordinates without an invented code-unit offset; `use` identifies
`field-type`, `parameter-type[N]`, `return-type`, `annotation` or `static-value`.

Call-site and method-handle references expand through the shared checked reader.
Their `use` retains the original instruction and reference path, including
bootstrap/member kinds and encoded-value byte positions. This is encoded
reference evidence, not a claim of runtime dispatch. A broken dynamic suffix
retains established header/argument leaves and an explicit local issue.

For method definitions, select a relationship instead of reference sites:

```sh
diana xref app.apk method 'Lexample/I;->run()V' --exact --relation implementations
diana xref app.apk method 'Lexample/Base;->run()V' --exact --relation overrides
diana xref app.apk impl example.I --exact --recursive
```

These queries consume input declarations, flags and hierarchy paths without
opening method bodies. Results retain actual declaring methods: inherited
implementations do not fabricate methods in subclasses. `use` names the receiving
class and witness path, so one declaration can appear for multiple receivers.
`--class` selects the receiver for method-relationship queries. Interface default
methods remain explicitly labeled candidates, not resolved runtime dispatch.
Unestablished return covariance, missing/ambiguous ancestors and conflicting
defaults produce Unknown issues. Caller expansion and method-relationship
selection cannot be combined.

## Resources

```sh
diana resources app.apk --filter app_name --substring
diana resources app.apk --filter 'https://' --substring --format json
diana xref app.apk resource 0x7f120123
diana xref app.apk resource string/api_host --substring
```

The catalog reads the input APK's `resources.arsc` only. Each configuration remains
a separate original row, with a physical-entry/byte locator. `default` identifies
a zero-qualifier configuration; other configurations retain their complete encoded
configuration as hexadecimal. Compact, dense, sparse and 16-bit entry-offset forms
share the checked chunk/string-pool readers. Complex values retain ordered map
entries; unsupported or damaged local values keep their available IDs/names and
explicit unavailability. Dynamic resource references remain raw, not linked to
external framework tables. Catalog schema 3 has the same coverage/count/issue
fields as xref.

Resource xref matches constant/array-payload and preparation/annotation integer
bits against catalog IDs. Every such hit is labeled a candidate: equal bits do
not prove resource access or data flow. Numeric IDs can still be searched when
names are absent or the input is a bare DEX; the name and resource coverage remain
explicitly unavailable. A resource-name/value search requires the resource table.

## Decompilation text and JSON

Text is the UTF-8 source delivered by the active Engine recovery backend.
Available expressions, original members, explicit operations and local recovery
gaps remain visible. Java legality or compilability is not an output gate.
Diagnostics are not hidden behind a verbosity flag.

An unavailable method body contains Diana warning comments with the recovery
reason and the project's issue URL. The diagnostic does not invent executable
`throw` or `return` statements. Original input throws remain ordinary code:

```text
// Diana: WARNING: Failed to decompile this method. Please report an issue at https://github.com/TsingShui/Diana/issues
// Diana: Method could not be decompiled during semantic recovery: <concrete reason>
```

When a DEX allocation and its direct constructor call name different owners, the
backend keeps separate operations instead of substituting a constructor:

```text
Child child = allocate-instance Child;
init-direct child, Lexample/Parent;-><init>(I)V, [value];
```

`allocate-instance` allocates the original type without running a constructor.
`init-direct` invokes the exact original target on that same reference. These
Java-like operations preserve the separate execution sites and surrounding
effects. They are not external helper calls or a claim of runtime verification.
Ordinary matching allocation/constructor pairs retain `new T(...)` syntax.

Schema 5 has these top-level fields:

- `schema_version: 5` and `command: "get-class" | "get-method"`.
- `selection`: physical `entry` (`null` for bare DEX), `logical` header
  ordinal, container-relative byte `header_offset`, Engine `class` key,
  optional `method` ID, `class_at` and optional `method_at`.
- `result`: the rendered publication with `class, notation, text`.
- `issues`: method-local recovery failures retained beside the published text;
  each entry carries the method identity, stage and concrete reason. A nonempty
  list makes the command exit nonzero after the complete publication is written.

`result.text` is byte-for-byte the text presentation. Local member failures
remain content of that publication and also appear in `issues`. Both formats
exit with code 1 and report the recovery failure on stderr after writing the
available result, including when `-o` selects a file. A shared rendering failure is returned as a
request error; an unfinished prefix is never reported as a successful complete
result.

For JVM input, schema 5 uses the same top-level keys and physical JVM identities.

- `selection.input_kind` is `"jvm"`. The selection carries `class` as the original
  descriptor, `class_at` as the class locator, and `method` and `method_at` as the
  original method ordinal and locator. Both method fields are `null` for class
  retrieval.
- `result` carries `class`, `notation`, `text` and `methods`. Each method entry
  carries its `at`, `ordinal`, `name`, `prototype` and original `access_flags`.
- Each `issues` entry carries `context` as its original class or member locator,
  `kind`, `stage`, `reason` and optional `range_bytes`. A present range is
  half-open relative to the member's original JVM bytecode. An issue that
  prevents proving a named selection unique can accompany its readable match.

## Query and manifest output

Query text is UTF-8 TSV with the column header. Display fields escape backslash,
tab, CR, LF and NUL; isolated surrogates remain escaped instead of being replaced.
Query JSON uses `{schema_version, command, items}`. `strings` uses schema 2 with
`at` and `value`. The locator retains the exact physical-entry identity. `xref` and `resources` schema 3 retain original locators and publish explicit
display totals, coverage and local issues as described above. Other table queries
remain schema 1.
`entries` reads the ZIP central directory only; it does not open or decompress
DEX payloads.

`manifest` uses XML or JSON schema 2 with `schema_version, command, status, xml,
warnings`. Recoverable AXML gaps appear in XML comments, JSON warnings and
stderr diagnostics. `--strict` reports a partial document as failure after publication.

## File publication and exit codes

Result serialization streams through one fallibly allocated transfer buffer to
stdout or a private temporary file beside the requested target. Large writes
bypass that buffer; buffering is not an output limit. A file is renamed into place
only after serialization and explicit flush complete. Writer/serializer/flush/rename failures do not replace the target.
A rendering failure can deliver a complete report with explicitly incomplete
source output.

A directory, symbolic-link target or input-file alias is refused. On Unix the
alias check also covers hard links. A closed stdout pipe is an output error,
not successful truncation. The CLI/host owns process termination; there are no
cooperative cancellation callbacks or numeric work/allocation/output quotas.

| Code | Meaning |
|---|---|
| 0 | A result was delivered, including local recovery gaps or a partial XML document |
| 1 | Input, unresolved selection, construction, rendering or output failure |
| 2 | Invalid command, flag or selector syntax |
| 3 | The requested single object or entry does not exist |
| 4 | The selector matches several definitions |

`extract <input> <entry> -o <file>` writes one physical record. Duplicate names
require `--entry-index`; name and index must agree. Size validation
applies to the original decompressed bytes. Binary XML is decoded by default;
`--raw` keeps the payload. An existing extraction target needs `--force`.
Extraction refuses directories, symbolic links and input aliases.

## Development

Build from the repository root:

```sh
cargo build --locked -p diana
cargo run --locked -p diana -- get-class classes.dex 'Lexample/Main;'
cargo run --locked -p diana -- get-method classes.dex 'Lexample/Main;->run()V' --format json
```

### Performance instrumentation

The optional `perf` feature adds fastrace phase spans and aggregated request
counters. Build the profiling caller explicitly:

```sh
cargo build --release --locked -p diana --features perf --example app_profile
target/release/examples/app_profile xref app.apk field INSTANCE \
  --substring --jobs 12 --no-limit --format json >/dev/null
```

The caller writes the `{"record":"perf",...}` summary to stderr alongside
the fastrace spans. Use a normal release build for wall-clock and RSS baselines:
the counters themselves add measurement overhead. For class and method
decompilation, `DEXDEC_METHOD_STATS=1` and `DEXDEC_BATCH_STATS=1` expose the
engine's per-method and per-class phase records.

The xref summary separates `class_walk_ms` (the whole class-data callback walk)
from `class_data_parse_ms` (record parsing outside the per-method callback).
`declaration_context_ms`, `annotation_*`, and `batch_*` counters split the
remaining declaration and reference-resolution costs. Compare a one-worker run
to identify intrinsic hotspots, then use the normal worker count for wall-clock
and resource measurements.

For recovery behavior, inspect the public `Engine` entry and its consumers in
`crates/diana-decomp/src/engine.rs`. The retired stage-inspection shell is not
part of the current package.
