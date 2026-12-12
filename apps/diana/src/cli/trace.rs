use super::output::{Failure, publish_with};
use crate::analysis::{
    jvm::JvmRoots,
    selector,
    trace::{self, Document},
};
use diana_decomp::{
    ir::MethodReference,
    trace::{Input, Site, Source},
};
use std::{io::Write, path::PathBuf};

mod html;

#[derive(Clone, Copy, clap::ValueEnum)]
enum Format {
    Text,
    Json,
    Html,
}

#[derive(clap::Args)]
pub struct Args {
    /// Input APK or DEX
    input: PathBuf,
    /// Original method locator or full owner/name/prototype reference
    selector: String,
    /// Include required branch edges and their operand sources
    #[arg(long)]
    conditions: bool,
    /// Maximum static/direct call depth (0 through 8)
    #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(u8).range(0..=8))]
    call_depth: u8,
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
    #[arg(short, long)]
    output: Option<PathBuf>,
}

#[derive(clap::Args)]
#[command(group(clap::ArgGroup::new("site").required(true).args(["list", "pc", "callee"])))]
#[command(group(clap::ArgGroup::new("operand").required(true).args(["list", "argument", "receiver"])))]
pub struct ArgumentArgs {
    #[command(flatten)]
    common: Args,
    /// List reachable invocation PCs, method references and argument counts
    #[arg(long)]
    list: bool,
    /// Exact DEX method reference to match across reachable invokes
    #[arg(long)]
    callee: Option<MethodReference>,
    /// Original invoke offset in DEX code units (decimal or 0x...)
    #[arg(long, value_parser = code_offset)]
    pc: Option<u32>,
    /// Zero-based argument ordinal, excluding receiver. Wide values count once
    #[arg(long)]
    argument: Option<u16>,
    /// Trace the invocation receiver
    #[arg(long)]
    receiver: bool,
}

fn code_offset(text: &str) -> Result<u32, std::num::ParseIntError> {
    match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(hex) => u32::from_str_radix(hex, 16),
        None => text.parse(),
    }
}

pub fn argument(args: ArgumentArgs) -> Result<(), Failure> {
    if args.list {
        return publish(args.common, Source::Sites);
    }
    let site = match (args.pc, args.callee.as_ref()) {
        (Some(pc), None) => Site::Pc(pc),
        (None, Some(callee)) => Site::Callee(callee),
        _ => unreachable!("clap requires one call site"),
    };
    let input = args.argument.map_or(Input::Receiver, Input::Argument);
    publish(args.common, Source::Invoke(site, input))
}

pub fn run(args: Args) -> Result<(), Failure> {
    publish(args, Source::Return)
}

fn publish(args: Args, source: Source<'_>) -> Result<(), Failure> {
    let scope = super::open_scope(&args.input, args.output.as_deref())?;
    if JvmRoots::supports(&scope) {
        return Err(Failure {
            code: 2,
            message: format!(
                "{} requires an APK or DEX input",
                match source {
                    Source::Return => "trace-return",
                    Source::Sites | Source::Invoke(..) => "trace-argument",
                }
            ),
        });
    }
    let selector = selector::method(&args.selector).map_err(|e| Failure {
        code: e.code(),
        message: e.to_string(),
    })?;
    let doc =
        trace::run(&scope, &selector, source, args.call_depth, args.conditions).map_err(|e| {
            Failure {
                code: e.code(),
                message: e.to_string(),
            }
        })?;
    publish_with(args.output.as_deref(), &args.input, |writer| {
        match args.format {
            Format::Text => write_text(writer, &doc),
            Format::Html => html::write(writer, &doc),
            Format::Json => serde_json::to_writer(writer, &doc).map_err(|e| Failure {
                code: 1,
                message: e.to_string(),
            }),
        }
    })?;
    if !doc.issues.is_empty() {
        return Err(Failure {
            code: 1,
            message: "trace contains unavailable evidence; partial result published".into(),
        });
    }
    Ok(())
}

fn write_text(writer: &mut dyn Write, doc: &Document) -> Result<(), Failure> {
    if doc.list {
        write!(writer, "Reachable invocation sites").map_err(Failure::output)?;
    } else if let Some(selection) = &doc.selection {
        write!(writer, "Sources for {selection}").map_err(Failure::output)?;
    } else {
        write!(writer, "Return sources").map_err(Failure::output)?;
    }
    writeln!(
        writer,
        " (call depth {}{})",
        doc.call_depth,
        if doc.conditions {
            ", with conditions"
        } else {
            ""
        }
    )
    .map_err(Failure::output)?;
    if !doc.nodes.is_empty() {
        super::outline::write_tree(
            writer,
            &doc.nodes,
            0,
            |node| node.source.parent,
            |writer, id, node| {
                let source = &node.source;
                write!(writer, "#{id} ").map_err(Failure::output)?;
                if !matches!(source.kind, "parameter" | "link" | "value")
                    && source.kind != source.text
                {
                    write!(writer, "{} ", source.kind).map_err(Failure::output)?;
                }
                write!(writer, "{}", source.text).map_err(Failure::output)?;
                if let Some(at) = &node.at {
                    write!(writer, " [{at}]").map_err(Failure::output)?;
                } else {
                    write!(writer, " [#{}", source.frame).map_err(Failure::output)?;
                    if let Some(pc) = source.pc {
                        write!(writer, " +0x{pc:x}").map_err(Failure::output)?;
                    }
                    write!(writer, "]").map_err(Failure::output)?;
                }
                Ok(())
            },
        )?;
    }
    for issue in &doc.issues {
        writeln!(writer, "! {issue}").map_err(Failure::output)?;
    }
    Ok(())
}
