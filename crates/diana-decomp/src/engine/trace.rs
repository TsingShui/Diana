//! Demand-driven backwards slices over canonical DEX SSA. Every invocation
//! gets a fresh value map so arguments from different sites cannot alias.
use super::{method_cfg, Engine};
use crate::ir::analysis::{
    ClassHierarchyIndex, DominatorTree, InsnPosition, ObjectInitializations, SsaValueGraph, SsaVar,
};
use crate::ir::passes::CfgPipeline;
use crate::ir::{
    BlockId, EdgeKind, InsnArg, InsnNode, InsnType, InvokeType, MemberReference, MethodContext,
    MethodReference, CFG,
};
use crate::{ClassKey, MethodKey, RequestError};
use std::cell::OnceCell;
use std::collections::{HashMap, VecDeque};

mod conditions;

const MAX_NODES: usize = 4096;
const MAX_BODIES: usize = 64;
pub const MAX_DEPTH: u8 = 8;
const MAX_TEXT: usize = 1 << 20;

/// An exact physical PC (DEX code units) or all ordinary calls referencing
/// the named method. Dynamic call-site prototypes require a PC.
#[derive(Clone, Copy)]
pub enum Site<'a> {
    Pc(u32),
    Callee(&'a MethodReference),
}

#[derive(Clone, Copy)]
pub enum Input {
    Receiver,
    Argument(u16),
}

impl std::fmt::Display for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Receiver => f.write_str("receiver"),
            Self::Argument(i) => write!(f, "argument[{i}]"),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Source<'a> {
    Return,
    Sites,
    Invoke(Site<'a>, Input),
}

#[derive(serde::Serialize)]
pub struct Node {
    pub parent: Option<usize>,
    /// Index of the method activation owning this site, including caller
    /// operands reached from a parameter in a nested activation.
    pub frame: usize,
    pub kind: &'static str,
    pub text: String,
    pub pc: Option<u32>,
    pub link: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge: Option<conditions::Edge>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<Layout>,
    #[serde(skip)]
    pub method: Option<MethodKey>,
}

pub struct Trace {
    pub nodes: Vec<Node>,
    pub issues: Vec<String>,
}

type Lookup<'a> = dyn Fn(&str) -> Result<ClassKey, &'static str> + 'a;
struct Walk<'a, 'i> {
    engine: &'a Engine<'i>,
    lookup: &'a Lookup<'a>,
    result: Trace,
    path: Vec<MethodKey>,
    bodies: usize,
    text_left: usize,
    source: Source<'a>,
    conditions: bool,
    condition_work: Option<usize>,
}

struct Body {
    cfg: CFG,
    inputs: Vec<u32>,
    calls: HashMap<u32, Result<Layout, String>>,
    instance: bool,
}

#[derive(Clone, Copy, serde::Serialize)]
pub struct Layout {
    pub receiver: bool,
    pub arguments: usize,
}

impl Layout {
    fn validate(self, insn: &InsnNode) -> Result<Self, &'static str> {
        if insn.payload.invoke_type.map(InvokeType::has_receiver) == Some(self.receiver)
            && insn.args.len() == self.arguments + usize::from(self.receiver)
        {
            Ok(self)
        } else {
            Err("invoke and DEX operand layouts disagree")
        }
    }

    fn index(self, input: Input) -> Result<usize, String> {
        match input {
            Input::Receiver if self.receiver => Ok(0),
            Input::Receiver => Err("invoke has no receiver".into()),
            Input::Argument(i) if usize::from(i) < self.arguments => {
                Ok(usize::from(i) + usize::from(self.receiver))
            }
            Input::Argument(_) => Err(format!(
                "{input} outside {} declared arguments",
                self.arguments
            )),
        }
    }
}

impl Body {
    fn instruction(&self, position: InsnPosition) -> Option<&InsnNode> {
        self.cfg.block(position.block)?.insns.get(position.index)
    }

    fn layout(&self, insn: &InsnNode) -> Result<Layout, String> {
        self.calls
            .get(&insn.offset)
            .ok_or("missing DEX invoke layout")?
            .as_ref()
            .map_err(Clone::clone)?
            .validate(insn)
            .map_err(String::from)
    }
}

// Each entry identifies a formal actually needed by the return slice and
// the node under which to attach the corresponding caller operand.
type Demands = Vec<(usize, usize)>;

impl Engine<'_> {
    /// Trace possible normal return operands. The caller supplies a unique
    /// class index for this input. Every hit is checked against its owner.
    pub fn trace_return(
        &self,
        root: MethodKey,
        depth: u8,
        lookup: &Lookup<'_>,
    ) -> Result<Trace, RequestError> {
        self.trace_values(root, Source::Return, depth, false, lookup)
    }

    /// Slice only the selected operand(s) in the root. Nested activations
    /// follow returned values, resolving their required formals at each call.
    pub fn trace_values(
        &self,
        root: MethodKey,
        source: Source<'_>,
        depth: u8,
        conditions: bool,
        lookup: &Lookup<'_>,
    ) -> Result<Trace, RequestError> {
        let mut walk = Walk {
            source,
            conditions,
            condition_work: Some(conditions::MAX_WORK),
            engine: self,
            lookup,
            result: Trace {
                nodes: Vec::new(),
                issues: Vec::new(),
            },
            path: Vec::new(),
            bodies: 0,
            text_left: MAX_TEXT,
        };
        walk.path
            .try_reserve(usize::from(MAX_DEPTH) + 1)
            .map_err(RequestError::Allocation)?;
        if let Err(stop) = walk.method(root, None, depth.min(MAX_DEPTH), None) {
            match stop {
                Stop::Limit(reason) => walk.result.issues.push(reason.into()),
                Stop::Resource(error) => return Err(error),
            }
        }
        Ok(walk.result)
    }

    fn trace_body(
        &self,
        key: MethodKey,
        expected: Option<(bool, usize)>,
    ) -> Result<(String, Option<Body>), String> {
        let image = self.image(key.class.dex).ok_or("image unavailable")?;
        let facts = self.class_facts(key.class).map_err(|e| e.to_string())?;
        let source = image
            .index
            .method_source(&facts, key.method)
            .map_err(|e| e.to_string())?;
        let decl = source.declaration();
        let string = |units: &[u16]| String::from_utf16(units).map_err(|e| e.to_string());
        let owner = string(facts.descriptor().units())?;
        let name = string(decl.name_units())?;
        let prototype = string(decl.prototype_units())?;
        let label = format!("{owner}->{name}{prototype}");
        if matches!(source.raw(), crate::input::RawPrintable::Declaration) {
            return Ok((label, None));
        }
        let outcome = image
            .index
            .decode_scoped_method_source(&source, None)
            .map_err(|e| e.to_string())?;
        let decoded = outcome.decoded.ok_or_else(|| {
            outcome
                .error
                .map_or_else(|| "no decoded body".into(), |e| e.to_string())
        })?;
        let entry = decoded.entry();
        let instance = entry.this().is_some();
        let count = entry.parameters().len() + usize::from(instance);
        if expected.is_some_and(|layout| layout != (instance, count)) {
            return Err("invoke and entry layouts disagree".into());
        }
        let mut inputs = Vec::new();
        inputs.try_reserve_exact(count).map_err(|e| e.to_string())?;
        inputs.extend(entry.this().into_iter().map(|slot| slot.start.0));
        inputs.extend(entry.parameters().iter().map(|p| p.slot().start.0));
        let context = MethodContext::new(
            owner.parse().map_err(|_| "invalid owner")?,
            name,
            prototype.parse().map_err(|_| "invalid prototype")?,
            !instance,
        );
        // P1 retains raw words for a bad invoke layout. They cannot be
        // associated with declared parameter ordinals.
        let mut calls = HashMap::new();
        for (pc, layout) in decoded.invoke_layouts() {
            calls.try_reserve(1).map_err(|e| e.to_string())?;
            calls.insert(
                pc.0,
                layout
                    .map(|layout| Layout {
                        receiver: layout.has_receiver(),
                        arguments: layout.arguments().len(),
                    })
                    .map_err(|e| e.to_string()),
            );
        }
        let cfg = method_cfg(context, decoded.into_ir()?);
        Ok((
            label,
            Some(Body {
                calls,
                cfg,
                inputs,
                instance,
            }),
        ))
    }
}

impl Site<'_> {
    fn matches(self, insn: &InsnNode) -> bool {
        if insn.insn_type != InsnType::Invoke {
            return false;
        }
        match self {
            Self::Pc(pc) => insn.offset == pc,
            Self::Callee(callee) => {
                !matches!(
                    insn.payload.invoke_type,
                    None | Some(InvokeType::Custom | InvokeType::Polymorphic)
                ) && matches!(insn.payload.reference.as_deref(), Some(MemberReference::Method(reference)) if reference == callee)
            }
        }
    }
}

struct Control<'a> {
    frame: usize,
    source: Source<'a>,
    depth: u8,
    body: &'a Body,
    tree: &'a DominatorTree,
    values: &'a SsaValueGraph,
    objects: OnceCell<Result<Allocations, String>>,
}

// Initialization is context about an allocated object, not another
// producer of its identity. Build the existing SSA alias facts only if
// a query actually reaches an allocation. A bad constructor must not
// discard independent scalar inputs from the same method.
struct Allocations {
    facts: ObjectInitializations,
    index: HashMap<InsnPosition, usize>,
}

impl Control<'_> {
    fn constructors(&self, position: InsnPosition) -> Result<&[InsnPosition], String> {
        let allocations = self
            .objects
            .get_or_init(|| {
                let facts = ObjectInitializations::analyze_with_dominators(
                    &self.body.cfg,
                    self.values,
                    &ClassHierarchyIndex::default(),
                    Some(self.tree),
                )
                .map_err(|error| error.to_string())?;
                let mut index = HashMap::new();
                index
                    .try_reserve(facts.entries().len())
                    .map_err(|error| error.to_string())?;
                for (id, object) in facts.entries().iter().enumerate() {
                    index.insert(object.allocation, id);
                }
                Ok(Allocations { facts, index })
            })
            .as_ref()
            .map_err(Clone::clone)?;
        let id = allocations
            .index
            .get(&position)
            .ok_or("no associated initialization")?;
        Ok(&allocations.facts.entries()[*id].constructors)
    }
}

enum Stop {
    Resource(RequestError),
    Limit(&'static str),
}
impl From<std::collections::TryReserveError> for Stop {
    fn from(error: std::collections::TryReserveError) -> Self {
        Self::Resource(RequestError::Allocation(error))
    }
}

#[derive(Default)]
struct Local {
    seen: HashMap<SsaVar, usize>,
    pending: VecDeque<(usize, SsaVar)>,
    demands: Demands,
    guards: HashMap<(BlockId, BlockId, EdgeKind), usize>,
}

impl Walk<'_, '_> {
    fn push(
        &mut self,
        frame: usize,
        parent: Option<usize>,
        kind: &'static str,
        text: String,
        pc: Option<u32>,
    ) -> Result<usize, Stop> {
        let id = self.result.nodes.len();
        if id >= MAX_NODES {
            return Err(Stop::Limit("trace stopped at 4096 nodes"));
        }
        self.text_left = self
            .text_left
            .checked_sub(text.len())
            .ok_or(Stop::Limit("trace stopped at 1 MiB of labels"))?;
        self.result.nodes.try_reserve(1)?;
        self.result.nodes.push(Node {
            frame,
            parent,
            kind,
            text,
            pc,
            link: None,
            edge: None,
            layout: None,
            method: None,
        });
        Ok(id)
    }

    fn issue(&mut self, frame: usize, parent: usize, reason: String) -> Result<(), Stop> {
        let id = self.push(frame, Some(parent), "unavailable", reason, None)?;
        self.result.issues.try_reserve(1)?;
        self.result
            .issues
            .push(format!("#{id} {}", self.result.nodes[id].text));
        Ok(())
    }

    fn method(
        &mut self,
        key: MethodKey,
        parent: Option<usize>,
        depth: u8,
        expected: Option<(bool, usize)>,
    ) -> Result<Demands, Stop> {
        let frame = self.result.nodes.len();
        let body = self.engine.trace_body(key, expected);
        let label = body.as_ref().map_or_else(
            |_| format!("method#{}", key.method.0),
            |(label, _)| label.clone(),
        );
        self.push(frame, parent, "method", label, None)?;
        self.result.nodes[frame].method = Some(key);
        self.bodies += 1;
        self.path.push(key);
        let result = match body {
            Ok((_, Some(mut body))) => self.slice(frame, &mut body, depth),
            Ok((_, None)) => {
                let boundary = self.push(
                    frame,
                    Some(frame),
                    "boundary",
                    "declaration without DEX code".into(),
                    None,
                )?;
                if let Some((receiver, count)) = expected {
                    self.context_inputs(frame, boundary, receiver, count)
                } else {
                    if matches!(self.source, Source::Invoke(..)) {
                        self.issue(frame, boundary, "no invocation sites in declaration".into())?;
                    }
                    Ok(Vec::new())
                }
            }
            Err(reason) => {
                self.issue(frame, frame, reason)?;
                Ok(Vec::new())
            }
        };
        self.path.pop();
        result
    }

    fn slice(&mut self, frame: usize, body: &mut Body, depth: u8) -> Result<Demands, Stop> {
        let mut local = Local::default();
        let source = if frame == 0 {
            self.source
        } else {
            Source::Return
        };
        let hierarchy = ClassHierarchyIndex::default();
        let (analysis, tree) = match CfgPipeline::new(&hierarchy).analyze_registers(&mut body.cfg) {
            Ok(result) => result,
            Err(error) => {
                self.issue(frame, frame, error.to_string())?;
                return Ok(Vec::new());
            }
        };
        let control = Control {
            frame,
            source,
            depth,
            body,
            values: &analysis.values,
            tree: &tree,
            objects: OnceCell::new(),
        };
        self.roots(&control, &mut local)?;
        while let Some((id, var)) = local.pending.pop_front() {
            self.expand(&control, id, var, &mut local)?;
        }
        Ok(local.demands)
    }

    fn roots(&mut self, control: &Control<'_>, local: &mut Local) -> Result<(), Stop> {
        let frame = control.frame;
        let body = control.body;
        let source = control.source;
        let mut found = false;
        for block in body.cfg.blocks_iter() {
            for insn in &block.insns {
                let id = match source {
                    Source::Return if insn.insn_type == InsnType::Return => {
                        let id = self.push(
                            frame,
                            Some(frame),
                            "return",
                            if insn.args.is_empty() {
                                "void"
                            } else {
                                "return"
                            }
                            .into(),
                            Some(insn.offset),
                        )?;
                        for arg in &insn.args {
                            self.operand(frame, id, arg, local)?;
                        }
                        id
                    }
                    Source::Sites if insn.insn_type == InsnType::Invoke => {
                        let layout = body.layout(insn);
                        let mut label = operation(insn);
                        if let Ok(layout) = &layout {
                            let receiver = if layout.receiver { "receiver, " } else { "" };
                            let suffix = if layout.arguments == 1 { "" } else { "s" };
                            label.push_str(&format!(
                                " ({receiver}{} argument{suffix})",
                                layout.arguments
                            ));
                        }
                        let id = self.push(frame, Some(frame), "site", label, Some(insn.offset))?;
                        match layout {
                            Ok(layout) => self.result.nodes[id].layout = Some(layout),
                            Err(reason) => self.issue(frame, id, reason)?,
                        }
                        id
                    }
                    Source::Invoke(site, input) if site.matches(insn) => {
                        let id = self.push(
                            frame,
                            Some(frame),
                            "site",
                            format!("{input} of {}", operation(insn)),
                            Some(insn.offset),
                        )?;
                        match body.layout(insn).and_then(|layout| {
                            self.result.nodes[id].layout = Some(layout);
                            layout.index(input)
                        }) {
                            Ok(index) => self.operand(frame, id, &insn.args[index], local)?,
                            Err(reason) => self.issue(frame, id, reason)?,
                        }
                        id
                    }
                    _ => continue,
                };
                found = true;
                if self.conditions {
                    self.guards(control, id, block.id, local)?;
                }
            }
        }
        if !found {
            match source {
                Source::Return => {
                    self.push(
                        frame,
                        Some(frame),
                        "terminal",
                        "no reachable return".into(),
                        None,
                    )?;
                }
                Source::Sites => {
                    self.push(
                        frame,
                        Some(frame),
                        "terminal",
                        "no reachable DEX invokes".into(),
                        None,
                    )?;
                }
                Source::Invoke(..) => self.issue(
                    frame,
                    frame,
                    "no matching reachable DEX invoke (use --list for call sites)".into(),
                )?,
            }
        }
        Ok(())
    }

    fn expand(
        &mut self,
        control: &Control<'_>,
        id: usize,
        var: SsaVar,
        local: &mut Local,
    ) -> Result<(), Stop> {
        let frame = control.frame;
        let body = control.body;
        let values = control.values;
        if let Some(phi) = values.phi(var) {
            self.result.nodes[id].kind = "merge";
            for input in &phi.inputs {
                if self.conditions {
                    let incoming =
                        self.incoming(frame, id, input.predecessor, phi.block, input.edge_kind)?;
                    self.register(frame, incoming, input.value, local)?;
                    self.condition(
                        control,
                        incoming,
                        (input.predecessor, phi.block, input.edge_kind),
                        local,
                    )?;
                    self.guards(control, incoming, input.predecessor, local)?;
                } else {
                    self.register(frame, id, input.value, local)?;
                }
            }
            return Ok(());
        }
        let definition = values
            .value(var)
            .and_then(|v| v.definition)
            .and_then(|position| Some((position, body.instruction(position)?)));
        if let Some((position, insn)) = definition {
            let op = operation(insn);
            self.text_left = self
                .text_left
                .checked_sub(op.len() + 1)
                .ok_or(Stop::Limit("trace stopped at 1 MiB of labels"))?;
            let node = &mut self.result.nodes[id];
            node.pc = Some(insn.offset);
            node.text.push(' ');
            node.text.push_str(&op);
            if insn.insn_type == InsnType::Invoke {
                node.kind = "call";
                if let Err(reason) = body.layout(insn) {
                    self.issue(frame, id, reason)?;
                } else {
                    self.call(frame, id, insn, control.depth, local)?;
                }
            } else if insn.insn_type == InsnType::NewInstance {
                node.kind = "allocation";
                self.initialization(control, id, position, local)?;
            } else {
                if let Some(reason) = insn.payload.unavailable.as_deref() {
                    self.issue(frame, id, reason.into())?;
                }
                for arg in &insn.args {
                    self.operand(frame, id, arg, local)?;
                }
            }
        } else if let Some(index) = body
            .inputs
            .iter()
            .position(|&r| r == var.reg_num && var.version == 0)
        {
            let node = &mut self.result.nodes[id];
            node.kind = "parameter";
            node.text = if body.instance && index == 0 {
                "this".into()
            } else {
                format!("parameter[{}]", index - usize::from(body.instance))
            };
            local.demands.try_reserve(1)?;
            local.demands.push((index, id));
        } else {
            self.issue(frame, id, "missing SSA definition".into())?;
        }

        Ok(())
    }

    fn initialization(
        &mut self,
        control: &Control<'_>,
        id: usize,
        position: InsnPosition,
        local: &mut Local,
    ) -> Result<(), Stop> {
        let frame = control.frame;
        let constructors = match control.constructors(position) {
            Ok(constructors) => constructors,
            Err(reason) => return self.issue(frame, id, reason),
        };
        // At a constructor's own receiver the object is still uninitialized.
        // No alternative initialization of that allocation produced it either.
        if let Source::Invoke(site, Input::Receiver) = control.source {
            if constructors.iter().any(|&position| {
                control
                    .body
                    .instruction(position)
                    .is_some_and(|insn| site.matches(insn))
            }) {
                return Ok(());
            }
        }
        for &constructor in constructors {
            let Some(insn) = control.body.instruction(constructor) else {
                self.issue(frame, id, "missing initialization instruction".into())?;
                continue;
            };
            let call = self.push(
                frame,
                Some(id),
                "initialization",
                operation(insn),
                Some(insn.offset),
            )?;
            match control.body.layout(insn) {
                Ok(layout) if layout.receiver => {
                    self.result.nodes[call].layout = Some(layout);
                    for (ordinal, arg) in insn.args.iter().skip(1).enumerate() {
                        let input = self.push(
                            frame,
                            Some(call),
                            "input",
                            format!("argument[{ordinal}]"),
                            None,
                        )?;
                        self.operand(frame, input, arg, local)?;
                    }
                }
                Ok(_) => self.issue(frame, call, "initialization requires a receiver".into())?,
                Err(reason) => self.issue(frame, call, reason)?,
            }
            if self.conditions {
                self.guards(control, call, constructor.block, local)?;
            }
        }
        Ok(())
    }

    fn register(
        &mut self,
        frame: usize,
        parent: usize,
        var: SsaVar,
        local: &mut Local,
    ) -> Result<(), Stop> {
        if let Some(&first) = local.seen.get(&var) {
            let id = self.push(frame, Some(parent), "link", format!("see #{first}"), None)?;
            self.result.nodes[id].link = Some(first);
        } else {
            let id = self.push(
                frame,
                Some(parent),
                "value",
                format!("v{}.{}", var.reg_num, var.version),
                None,
            )?;
            local.seen.try_reserve(1)?;
            local.seen.insert(var, id);
            local.pending.try_reserve(1)?;
            local.pending.push_back((id, var));
        }
        Ok(())
    }

    fn operand(
        &mut self,
        frame: usize,
        parent: usize,
        arg: &InsnArg,
        local: &mut Local,
    ) -> Result<(), Stop> {
        if let Some(var) = arg.as_register().and_then(SsaVar::from_reg) {
            self.register(frame, parent, var, local)?;
        } else if let Some(value) = arg.literal_value() {
            self.push(frame, Some(parent), "literal", value.to_string(), None)?;
        } else {
            self.issue(frame, parent, "operand has no SSA identity".into())?;
        }
        Ok(())
    }

    fn resolve(&self, reference: &MethodReference) -> Result<MethodKey, String> {
        let owner = reference.owner.to_descriptor();
        let class = (self.lookup)(&owner)?;
        let facts = self.engine.class_facts(class).map_err(|e| e.to_string())?;
        if !facts
            .descriptor()
            .units()
            .iter()
            .copied()
            .eq(owner.encode_utf16())
            || !facts.method_traversal_complete()
        {
            return Err("unverified owner or incomplete declaration directory".into());
        }
        let method = facts
            .resolve_method(
                &reference.name.encode_utf16().collect::<Vec<_>>(),
                &reference
                    .descriptor
                    .to_string()
                    .encode_utf16()
                    .collect::<Vec<_>>(),
            )
            .map_err(|e| e.to_string())?;
        Ok(MethodKey { class, method })
    }

    fn call(
        &mut self,
        frame: usize,
        id: usize,
        insn: &InsnNode,
        depth: u8,
        local: &mut Local,
    ) -> Result<(), Stop> {
        let reason = match (insn.payload.invoke_type, insn.payload.reference.as_deref()) {
            (
                Some(kind @ (InvokeType::Static | InvokeType::Direct)),
                Some(MemberReference::Method(reference)),
            ) => {
                if depth == 0 {
                    "call depth limit".into()
                } else if self.bodies >= MAX_BODIES {
                    "64 method body limit".into()
                } else {
                    match self.resolve(reference) {
                        Err(reason) => reason,
                        Ok(key) if self.path.contains(&key) => "recursive call".into(),
                        Ok(key) => {
                            let demands = self.method(
                                key,
                                Some(id),
                                depth - 1,
                                Some((kind.has_receiver(), insn.args.len())),
                            )?;
                            for (index, parent) in demands {
                                self.operand(frame, parent, &insn.args[index], local)?;
                            }
                            return Ok(());
                        }
                    }
                }
            }
            _ => "dynamic or unsupported dispatch".into(),
        };
        let boundary = self.push(frame, Some(id), "boundary", reason, None)?;
        // A boundary exposes call operands only as context. They may be
        // ignored by the implementation, unlike a resolved return slice.
        let receiver = insn
            .payload
            .invoke_type
            .is_some_and(InvokeType::has_receiver);
        for (index, input) in self.context_inputs(frame, boundary, receiver, insn.args.len())? {
            self.operand(frame, input, &insn.args[index], local)?;
        }
        Ok(())
    }

    fn context_inputs(
        &mut self,
        frame: usize,
        boundary: usize,
        receiver: bool,
        count: usize,
    ) -> Result<Demands, Stop> {
        let mut inputs = Vec::new();
        inputs.try_reserve_exact(count)?;
        for index in 0..count {
            let role = if receiver && index == 0 {
                "receiver".into()
            } else {
                format!("argument[{}]", index - usize::from(receiver))
            };
            let input = self.push(frame, Some(boundary), "input", role, None)?;
            inputs.push((index, input));
        }
        Ok(inputs)
    }
}

fn operation(insn: &InsnNode) -> String {
    let mut op = format!("{:?}", insn.insn_type);
    if let Some(arith) = insn.payload.arith_op {
        op = format!("{arith:?}");
    }
    if let Some(kind) = insn.payload.invoke_type {
        op = format!("invoke-{kind:?}").to_ascii_lowercase();
    }
    if let Some(ty) = insn
        .payload
        .cast_type
        .as_deref()
        .or(insn.payload.class_type.as_deref())
    {
        op.push_str(&format!(" {}", ty.to_descriptor()));
    }
    if let Some(reference) = insn.payload.reference.as_deref() {
        match (insn.payload.invoke_type, reference) {
            (
                Some(kind @ (InvokeType::Custom | InvokeType::Polymorphic)),
                MemberReference::Method(method),
            ) => {
                let prefix = if kind == InvokeType::Custom {
                    "bootstrap "
                } else {
                    ""
                };
                op.push_str(&format!(
                    " {prefix}{}->{} (call-site {})",
                    method.owner.to_descriptor(),
                    method.name,
                    method.descriptor
                ));
            }
            _ => op.push_str(&format!(" {reference}")),
        }
    }
    if let Some(value) = insn.payload.string_value.as_deref() {
        let units = value.as_utf16();
        let end = units.len().min(128);
        op.push_str(" \"");
        for decoded in char::decode_utf16(units[..end].iter().copied()) {
            match decoded {
                Ok(c) => op.extend(c.escape_debug()),
                Err(error) => op.push_str(&format!("\\u{:04x}", error.unpaired_surrogate())),
            }
        }
        op.push('"');
        if end < units.len() {
            op.push_str(" [truncated at 128 UTF-16 units]");
        }
    }
    op
}
