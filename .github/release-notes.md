## Diana CLI 0.4.32

- Use `frida-hook` to list Java methods in an APK or DEX and generate a passive
  Frida agent with the Java bridge import and optional class-loader selection.
- Preserve original branch values, shared switch continuations, and exception
  effects in recovered DEX conditions and return expressions.
- Improve DecBench report status handling, checkpoint replay, and coverage
  validation, with new DEX and JVM regression fixtures.

### Install or upgrade Diana

For macOS and Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/TsingShui/Diana/diana-v0.4.32/install.sh -o install-diana.sh
sh install-diana.sh diana-v0.4.32
```

To build the released CLI from source, use Rust 1.100 or newer and native
build tools.

```sh
cargo install --git https://github.com/TsingShui/Diana.git --tag diana-v0.4.32 --locked diana
```

Windows users can extract `diana.exe` from the matching ZIP and add it to PATH.
The archives contain the CLI executable and Apache-2.0 license. Linux and macOS
archives use `.tar.gz`. Windows archives use `.zip`. Linux binaries target musl.
