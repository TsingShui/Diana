# A void call with inputs from another DEX

This original Apache-2.0 fixture checks the CLI trace across two DEX entries.
The [caller](caller/Display.smali) invokes a [helper](helper/Numbers.smali)
using five consecutive words. The result becomes the first argument to a
void call. [Display.java](caller/Display.java) and
[Numbers.java](helper/Numbers.java) express the same choices. No constructor
is needed. The native publication has no modeled behavior.

## Independent expectations

- The caller is `Lfixture/Display;->render(IJII)V`, at `e0:l0:c0:m1` in
  the assembled example. Its calls are at offsets 0 and 4 in code units.
  The latter names `Lfixture/Display;->publish(IJ)V`.
- The helper is `Lfixture/Numbers;->select(IJII)I`, at `e1:l0:c0:m0`
  in the APK. The addition at 2 uses argument 2 and one. The return at
  4 follows the positive case. The return at 5 uses argument 3 on the
  nonpositive case. The test at 0 reads argument 0.
- The first publication input has two data sources and a control operand.
  The wide argument at ordinal 1 does not contribute to it. The second
  publication input is exactly that wide argument. A standalone caller
  has no helper body, so the boundary can only show call context.
- A throw from the helper prevents publication. These static checks cover
  operand identities and required edges, without executing an APK.

## Preparation and results

Run from the checkout root. The example used Apktool 3.0.3 with bundled
Smali 3.0.9-dev at API 24. Rebuild each source directory independently.

```sh
set -eu
fixture=quality/fixtures/composite/argument-flow
work=.cache/fixtures/argument-flow
mkdir -p "$work"
for side in caller helper; do
  stage=$(mktemp -d "$work/$side.XXXXXX")
  mkdir "$stage/smali"
  cp "$fixture/$side/"*.smali "$stage/smali/"
  printf 'version: 3.0.3\napkFileName: input.apk\nsdkInfo:\n  minSdkVersion: 24\n' > "$stage/apktool.yml"
  apktool b --no-apk "$stage"
  cp "$stage/build/apk/classes.dex" "$stage/classes.dex"
  dexdump -d "$stage/classes.dex"
  cp "$stage/classes.dex" "$fixture/$side/classes.dex"
done
python3 - "$fixture" "$work/input.apk" <<'PY'
from pathlib import Path
import sys, zipfile
with zipfile.ZipFile(sys.argv[2], "w", compression=zipfile.ZIP_DEFLATED) as output:
    for role, name in [("caller", "classes.dex"), ("helper", "classes2.dex")]:
        output.write(Path(sys.argv[1]) / role / "classes.dex", name)
PY
diana trace-argument "$work/input.apk" 'Lfixture/Display;->render(IJII)V' --list
diana trace-argument "$work/input.apk" 'Lfixture/Display;->render(IJII)V' \
  --pc 4 --argument 0 --conditions --format html -o "$work/argument.html"
cargo nextest run --locked -p diana --test trace_return_test
```

The checkout based on `1dfa533d` with the earlier return query could
only report the void return. The argument query reached both original
method locators, kept the two inputs separate and included the predicate
operand only when requested. The CLI regression checks these facts in
JSON and checks the same document in its standalone HTML presentation.
