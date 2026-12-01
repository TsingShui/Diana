//! Writes a declaration inventory or an inert Frida agent source file.

use std::io::Write;
use std::path::PathBuf;

use clap::Args;

use super::output::{Failure, publish_with};
use crate::analysis::frida;
use crate::analysis::input::InputKind;
use crate::analysis::selector::{self, SelectorError};

const TEMPLATE: &str = include_str!("frida_template.js");

#[derive(Args)]
pub(super) struct HookArgs {
    /// APK or standalone DEX file
    input: PathBuf,
    /// Original method coordinates or complete references from one class
    #[arg(required = true, num_args = 1.., value_name = "SELECTOR")]
    selectors: Vec<String>,
    /// List candidates for one class coordinate, descriptor or dotted name
    #[arg(long)]
    list: bool,
    /// Write the candidate table or agent source to this file
    #[arg(short, long)]
    output: Option<PathBuf>,
}

pub(super) fn run(args: HookArgs) -> Result<(), Failure> {
    let output = args.output.as_deref();
    let scope = super::open_scope(&args.input, output)?;
    let input = scope.input();
    let supported = input.kind() == InputKind::BareDex
        || input.archive().is_some_and(|directory| {
            directory
                .entries()
                .iter()
                .any(|entry| crate::analysis::apk::is_root_name(entry.name()))
        });
    if !supported {
        return Err(Failure {
            code: 1,
            message: "frida-hook requires an APK with root DEX or a standalone DEX".into(),
        });
    }

    if args.list {
        let [class] = args.selectors.as_slice() else {
            return Err(selector_failure(SelectorError::Syntax(
                "--list takes exactly one class selector",
            )));
        };
        let class = selector::class(class).map_err(selector_failure)?;
        let candidates = frida::candidates(&scope, &class).map_err(hook_failure)?;
        publish_with(output, &args.input, |writer| {
            writeln!(writer, "at\tkind\tstatus\tmethod").map_err(Failure::output)?;
            for method in candidates.methods {
                writeln!(
                    writer,
                    "{}\t{}\t{}\t{}",
                    method.at,
                    method.kind,
                    method.reason.unwrap_or("candidate"),
                    method.signature
                )
                .map_err(Failure::output)?;
            }
            Ok(())
        })?;
        if let Some(issue) = candidates.issue {
            return Err(Failure {
                code: 1,
                message: format!("candidate list is incomplete: {issue}"),
            });
        }
        return Ok(());
    }

    let selectors = args
        .selectors
        .iter()
        .map(|text| selector::method(text))
        .collect::<Result<Vec<_>, _>>()
        .map_err(selector_failure)?;
    let plan = frida::plan(&scope, &selectors).map_err(hook_failure)?;
    let (before, after) = TEMPLATE.split_once("__DIANA_HOOK_PLAN__").ok_or(Failure {
        code: 1,
        message: "Frida template is missing its plan placeholder".into(),
    })?;
    publish_with(output, &args.input, |writer| {
        writer
            .write_all(before.as_bytes())
            .map_err(Failure::output)?;
        serde_json::to_writer(&mut *writer, &plan)
            .map_err(|error| Failure::output(std::io::Error::other(error)))?;
        writer.write_all(after.as_bytes()).map_err(Failure::output)
    })
}

fn hook_failure(error: frida::HookError) -> Failure {
    Failure {
        code: error.code(),
        message: error.to_string(),
    }
}

fn selector_failure(error: SelectorError) -> Failure {
    hook_failure(error.into())
}
