//! Adapt the engine slice to physical APK/DEX locators.
use super::{
    at,
    decompile::{self, DecompileError},
    images::ImageSet,
    outline::OutlineError,
    request::RequestScope,
    selector::MethodSelector,
};
use diana_decomp::{ClassKey, Engine, MethodKey, RequestError, trace};
use serde::Serialize;

#[derive(Serialize)]
pub struct Node {
    #[serde(flatten)]
    pub source: trace::Node,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
}

#[derive(Serialize)]
pub struct Selection {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pc: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callee: Option<String>,
    /// None denotes the receiver.
    pub argument: Option<u16>,
}

impl std::fmt::Display for Selection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.argument {
            Some(i) => write!(f, "argument[{i}]")?,
            None => f.write_str("receiver")?,
        }
        if let Some(pc) = self.pc {
            write!(f, " at +0x{pc:x}")?;
        }
        if let Some(callee) = &self.callee {
            write!(f, " of {callee}")?;
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub struct Document {
    schema_version: u32,
    command: &'static str,
    pub call_depth: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection: Option<Selection>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub conditions: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub list: bool,
    pub nodes: Vec<Node>,
    pub issues: Vec<String>,
}

pub fn run(
    scope: &RequestScope,
    selector: &MethodSelector,
    source: trace::Source<'_>,
    call_depth: u8,
    conditions: bool,
) -> Result<Document, OutlineError> {
    let (images, resolved, index) =
        ImageSet::resolve_indexed(scope, &selector.class, super::image_jobs())
            .map_err(DecompileError::from)?;
    let selected = images.selection(&resolved);
    let engine = Engine::open_lazy(images.loaders().map_err(DecompileError::from)?);
    let class = ClassKey {
        dex: selected.image.dex,
        class_def: selected.class_def,
    };
    let facts = engine.class_facts(class)?;
    let method = decompile::select_method(&facts, selector)?;
    let (command, selection) = match source {
        trace::Source::Return => ("trace-return", None),
        trace::Source::Sites => ("trace-argument", None),
        trace::Source::Invoke(site, input) => {
            let (pc, callee) = match site {
                trace::Site::Pc(pc) => (Some(pc), None),
                trace::Site::Callee(reference) => (None, Some(reference.to_string())),
            };
            let argument = match input {
                trace::Input::Receiver => None,
                trace::Input::Argument(i) => Some(i),
            };
            (
                "trace-argument",
                Some(Selection {
                    pc,
                    callee,
                    argument,
                }),
            )
        }
    };
    let trace = engine.trace_values(
        MethodKey { class, method },
        source,
        call_depth,
        conditions,
        &|owner| {
            if !images.index_issues().is_empty() {
                return Err("incomplete class index");
            }
            index.unique(owner)
        },
    )?;
    let mut nodes = Vec::new();
    nodes
        .try_reserve_exact(trace.nodes.len())
        .map_err(RequestError::Allocation)?;
    for source in trace.nodes {
        let at = source.method.map(|key| {
            let image = &images.images()[key.class.dex.0 as usize];
            at::method_index(
                image.entry.map(|entry| entry.0),
                image.logical.0,
                key.class.class_def.0,
                key.method.0,
            )
        });
        nodes.push(Node { source, at });
    }
    let mut issues = trace.issues;
    issues
        .try_reserve(images.index_issues().len())
        .map_err(RequestError::Allocation)?;
    issues.extend_from_slice(images.index_issues());
    Ok(Document {
        schema_version: 1,
        list: matches!(source, trace::Source::Sites),
        command,
        selection,
        conditions,
        call_depth,
        nodes,
        issues,
    })
}
