use super::super::live_set::LiveSet;
use std::collections::{BTreeMap, BTreeSet};

use crate::ir::analysis::{SemanticFlowGraph, SemanticFlowPoint};
use crate::ir::{
    BlockId, InsnArg, InsnNode, InsnType, InstructionId, InstructionTree, InstructionVisitor,
    RegisterArg, CFG,
};
use crate::ir::{
    SemanticExpression, SemanticNode, SemanticPredicate, SemanticSiteId, SemanticStatement,
    SemanticVisitor,
};

use super::{edge_arguments::ContractedEdgeArguments, SourceVariableError, SsaClasses, SsaVar};

#[derive(Default)]
struct BlockLiveness {
    definitions: LiveSet,
    input: LiveSet,
    output: LiveSet,
    phi_definitions: LiveSet,
    transfers: std::ops::Range<usize>,
}

impl BlockLiveness {
    fn add_live_out(&mut self, word: usize, bits: u64) -> u64 {
        let new = self.output.add(word, bits);
        self.input.add(word, new & !self.definitions.word(word))
    }
}

/// Only instructions with a retained use or definition participate in
/// interference. Keep their positions for move-source exclusions and their
/// ordered operand indices in a common array across all physical blocks.
struct InstructionTransfer {
    position: usize,
    definition: Option<usize>,
    uses_end: usize,
}

pub(super) struct SsaLiveness {
    names: Box<[SsaVar]>,
    transfers: Vec<InstructionTransfer>,
    operands: Vec<usize>,
    block_ids: Box<[BlockId]>,
    blocks: Vec<BlockLiveness>,
    phi_uses: BTreeMap<(BlockId, BlockId, crate::ir::EdgeKind), LiveSet>,
}

impl SsaLiveness {
    #[cfg(test)]
    pub(super) fn analyze(
        cfg: &CFG,
        retained: &BTreeSet<SsaVar>,
    ) -> Result<Self, SourceVariableError> {
        Self::from_names(cfg, retained.iter().copied().collect())
    }

    pub(super) fn from_names(cfg: &CFG, names: Box<[SsaVar]>) -> Result<Self, SourceVariableError> {
        let block_ids: Box<[_]> = cfg.blocks.keys().copied().collect();
        if names.is_empty() {
            // Empty live ranges still distinguish existing blocks from absent
            // successors for edge queries and malformed graph diagnostics.
            for &source in cfg.blocks.keys().rev() {
                for &(target, _) in cfg.successors_with_kind(source) {
                    if !cfg.blocks.contains_key(&target) {
                        return Err(SourceVariableError::MissingBlock(target));
                    }
                }
            }
            return Ok(Self {
                names,
                transfers: Vec::new(),
                operands: Vec::new(),
                phi_uses: BTreeMap::new(),
                block_ids,
                blocks: Vec::new(),
            });
        }
        let rows = super::super::ssa::RegisterRows::new(&names, |&name| name);
        let id = |name: SsaVar| rows.position(&names, name, |&value| value);
        let mut blocks = Vec::with_capacity(block_ids.len());
        let mut phi_uses = BTreeMap::<_, LiveSet>::new();
        let mut transfers = Vec::new();
        let mut operands = Vec::new();
        for (&block, body) in &cfg.blocks {
            let mut facts = BlockLiveness::default();
            let start = transfers.len();
            for (position, instruction) in body.insns.iter().enumerate() {
                let uses_start = operands.len();
                let definition = instruction
                    .result
                    .as_ref()
                    .and_then(SsaVar::from_reg)
                    .and_then(id);

                if instruction.insn_type == InsnType::Phi {
                    if let Some(result) = definition {
                        facts.phi_definitions.insert(result);
                    }
                    for (&(predecessor, edge_kind), argument) in
                        instruction.payload.phi_edges.iter().zip(&instruction.args)
                    {
                        if let Some(value) = argument
                            .as_register()
                            .and_then(SsaVar::from_reg)
                            .and_then(id)
                        {
                            phi_uses
                                .entry((predecessor, block, edge_kind))
                                .or_default()
                                .insert(value);
                        }
                    }
                } else {
                    for usage in InstructionUses::collect(instruction)
                        .into_iter()
                        .filter_map(id)
                    {
                        if !facts.definitions.contains(usage) {
                            facts.input.insert(usage);
                        }
                        operands.push(usage);
                    }
                }
                if definition.is_some() || operands.len() != uses_start {
                    transfers.push(InstructionTransfer {
                        position,
                        definition,
                        uses_end: operands.len(),
                    });
                }
                if let Some(result) = definition {
                    facts.definitions.insert(result);
                }
            }
            facts.transfers = start..transfers.len();
            blocks.push(facts);
        }

        let mut low_deltas = vec![0u64; blocks.len()];
        let mut pending = Vec::new();
        for (index, (&source, facts)) in block_ids.iter().zip(&mut blocks).enumerate().rev() {
            for (word, bits) in facts.input.words() {
                Self::enqueue(&mut pending, &mut low_deltas, index, word, bits);
            }
            for &(target, kind) in cfg.successors_with_kind(source) {
                if Self::position(&block_ids, target).is_none() {
                    return Err(SourceVariableError::MissingBlock(target));
                }
                if let Some(arguments) = phi_uses.get(&(source, target, kind)) {
                    for (word, bits) in arguments.words() {
                        let added = facts.add_live_out(word, bits);
                        Self::enqueue(&mut pending, &mut low_deltas, index, word, added);
                    }
                }
            }
        }
        while let Some((target, word, bits)) = pending.pop() {
            let bits = if word == 0 {
                std::mem::take(&mut low_deltas[target])
            } else {
                bits
            };
            let through = bits & !blocks[target].phi_definitions.word(word);
            if through == 0 {
                continue;
            }
            for &(source, _) in cfg.predecessors_with_kind(block_ids[target]) {
                if let Some(index) = Self::position(&block_ids, source) {
                    let added = blocks[index].add_live_out(word, through);
                    Self::enqueue(&mut pending, &mut low_deltas, index, word, added);
                }
            }
        }
        for facts in &mut blocks {
            facts.definitions = LiveSet::default();
        }
        Ok(Self {
            names,
            transfers,
            operands,
            block_ids,
            blocks,
            phi_uses,
        })
    }

    fn position(blocks: &[BlockId], block: BlockId) -> Option<usize> {
        let ordinal = block.raw() as usize;
        if blocks.get(ordinal) == Some(&block) {
            Some(ordinal)
        } else {
            blocks.binary_search(&block).ok()
        }
    }

    fn block(&self, block: BlockId) -> Result<Option<&BlockLiveness>, SourceVariableError> {
        let ordinal = Self::position(&self.block_ids, block)
            .ok_or(SourceVariableError::MissingBlock(block))?;
        // An empty name projection has the same empty facts at every known block.
        Ok(self.blocks.get(ordinal))
    }

    fn enqueue(
        pending: &mut Vec<(usize, usize, u64)>,
        low: &mut [u64],
        block: usize,
        word: usize,
        bits: u64,
    ) {
        if bits == 0 {
            return;
        }
        if word == 0 {
            let queued = low[block];
            low[block] |= bits;
            if queued != 0 {
                return;
            }
        }
        pending.push((block, word, bits));
    }

    /// Borrow the live names on a given CFG successor edge. Both consumers
    /// already walk actual edges. A phi operand is included once even if it
    /// also flows through the target block.
    pub(super) fn edge_live(
        &self,
        source: BlockId,
        target: BlockId,
        kind: crate::ir::EdgeKind,
    ) -> Result<impl Iterator<Item = &SsaVar>, SourceVariableError> {
        let facts = self.block(target)?;
        Ok(facts.into_iter().flat_map(move |facts| {
            let operands = self
                .phi_uses
                .get(&(source, target, kind))
                .into_iter()
                .flat_map(LiveSet::ids);
            facts
                .input
                .ids()
                .filter(|&value| !facts.phi_definitions.contains(value))
                .chain(operands.filter(|&value| {
                    !facts.input.contains(value) || facts.phi_definitions.contains(value)
                }))
                .map(|id| &self.names[id])
        }))
    }

    pub(super) fn normal_continuation_live(
        &self,
        cfg: &CFG,
        predecessor: BlockId,
    ) -> Result<BTreeSet<SsaVar>, SourceVariableError> {
        let mut live = BTreeSet::new();
        for &(successor, kind) in cfg.successors_with_kind(predecessor) {
            if kind == crate::ir::EdgeKind::Exception {
                continue;
            }
            live.extend(self.edge_live(predecessor, successor, kind)?.copied());
        }
        if let Some(result) = cfg.block(predecessor).and_then(|body| {
            body.insns.last().and_then(|instruction| {
                instruction
                    .can_throw()
                    .then(|| instruction.result.as_ref().and_then(SsaVar::from_reg))
                    .flatten()
            })
        }) {
            live.remove(&result);
        }
        Ok(live)
    }
}

type ExceptionalWrites = BTreeMap<InstructionId, Vec<(SsaVar, Option<SsaVar>)>>;
type Edges = foldhash::HashMap<SsaVar, foldhash::HashSet<SsaVar>>;
type Groups = foldhash::HashMap<SsaVar, SsaVar>;

#[derive(Default)]
pub(super) struct InterferenceGraph {
    groups: Option<Groups>,
    hard_edges: Edges,
    semantic_edges: Edges,
}

impl InterferenceGraph {
    pub(super) fn for_groups(groups: Option<Groups>) -> Self {
        Self {
            groups,
            ..Self::default()
        }
    }

    fn participates(&self, value: SsaVar) -> bool {
        self.groups
            .as_ref()
            .is_none_or(|groups| groups.contains_key(&value))
    }

    fn has_candidates(&self) -> bool {
        !self.groups.as_ref().is_some_and(|groups| groups.is_empty())
    }

    pub(super) fn build(
        self,
        semantic: &SemanticNode,
        liveness: &SsaLiveness,
        retained: &BTreeSet<SsaVar>,
        required_phis: &BTreeSet<SsaVar>,
        copies: &CopyLiveness<'_>,
        flow: impl FnOnce() -> std::sync::Arc<SemanticFlowGraph>,
    ) -> Result<Self, SourceVariableError> {
        let cfg = copies.cfg;
        let mut graph = self;
        let needs_interference = graph.has_candidates();
        if needs_interference {
            if let Ok(Some(facts)) = liveness.block(cfg.entry) {
                Self::add_clique(
                    graph.groups.as_ref(),
                    &mut graph.hard_edges,
                    facts.input.ids().map(|id| liveness.names[id]),
                );
            }
        }
        for (&block, body) in &cfg.blocks {
            let Some(facts) = liveness.block(block)? else {
                continue;
            };
            let mut live = facts.output.clone();
            for index in facts.transfers.clone().rev() {
                let step = &liveness.transfers[index];
                let start = index
                    .checked_sub(1)
                    .map_or(0, |i| liveness.transfers[i].uses_end);
                let uses = &liveness.operands[start..step.uses_end];
                if needs_interference {
                    Self::add_clique(
                        graph.groups.as_ref(),
                        &mut graph.hard_edges,
                        uses.iter().map(|&id| liveness.names[id]),
                    );
                }
                if let Some(id) = step.definition {
                    let definition = liveness.names[id];
                    if needs_interference && graph.participates(definition) {
                        let instruction = body
                            .insns
                            .get(step.position)
                            .ok_or(SourceVariableError::LivenessMismatch(block))?;
                        let move_source = (instruction.insn_type == InsnType::Move)
                            .then(|| instruction.args.first())
                            .flatten()
                            .and_then(InsnArg::as_register)
                            .and_then(SsaVar::from_reg);
                        for other in live
                            .ids()
                            .map(|id| liveness.names[id])
                            .filter(|value| *value != definition && Some(*value) != move_source)
                        {
                            graph.add(definition, other);
                        }
                    }
                    live.remove(id);
                }
                for &id in uses {
                    live.insert(id);
                }
            }
            if facts.input != live {
                return Err(SourceVariableError::LivenessMismatch(block));
            }
        }
        let semantic_liveness =
            SemanticLiveness::analyze(semantic, retained, copies, &mut graph, flow)?;
        semantic_liveness.add_recovered_phi_interference(copies, required_phis, &mut graph);
        if needs_interference {
            let mut materialized = semantic_liveness
                .sites
                .values()
                .flat_map(|site| site.definitions.iter().copied())
                .chain(copies.inputs.iter().copied())
                .collect();
            graph.protect_recovered_operands(copies, required_phis, &mut materialized);
            // A copied return can expose two original versions of a
            // register in one evaluation after value recovery.
            JointReturnReads {
                graph: &mut graph,
                materialized,
            }
            .visit_node(semantic);
        }
        Ok(graph)
    }

    /// Acyclic Phi allocation may share storage across mutually exclusive
    /// arms. That exception cannot extend to a concrete write that overwrites
    /// an input still needed by a recovered move, merge, or replayed guard.
    fn protect_recovered_operands(
        &mut self,
        copies: &CopyLiveness<'_>,
        required: &BTreeSet<SsaVar>,
        materialized: &mut BTreeSet<SsaVar>,
    ) {
        let mut forwards = BTreeMap::<SsaVar, Vec<SsaVar>>::new();
        let mut pending = Vec::new();
        for (block, insn) in copies
            .cfg
            .blocks
            .values()
            .flat_map(|block| block.insns.iter().map(move |insn| (block.id, insn)))
        {
            if !matches!(insn.insn_type, InsnType::Phi | InsnType::Move) {
                continue;
            }
            let Some(dest) = insn.result.as_ref().and_then(SsaVar::from_reg) else {
                continue;
            };
            let incoming = insn.insn_type == InsnType::Phi && required.contains(&dest);
            if incoming {
                materialized.insert(dest);
            }
            if copies.explicit(dest) {
                // Folding the computation into a move can turn a physical
                // register swap into two ordered, dependent assignments.
                // A Phi at a later join is not yet live at this move.
                self.require_distinct(dest, |other| {
                    copies.explicit(other)
                        || (dest.reg_num == other.reg_num
                            && required.contains(&other)
                            && (insn.insn_type == InsnType::Phi
                                || (copies.defined_on_entry)(other, block)))
                });
            } else if incoming {
                // An edge copy follows the arm's definition. It must not
                // overwrite an input still used by an inlined expression or
                // an old value read by a repeated comparison.
                let normal = insn
                    .payload
                    .phi_edges
                    .iter()
                    .all(|(_, kind)| !kind.is_exception());
                let mut constant_arm = None;
                for input in insn
                    .args
                    .iter()
                    .filter_map(InsnArg::as_register)
                    .filter_map(SsaVar::from_reg)
                {
                    // One edge can forward the guard itself while another
                    // supplies a constant. That implicit assignment has no
                    // statement at which ordinary liveness could see it.
                    if normal
                        && input != dest
                        && copies.replayed.contains(&input)
                        && *constant_arm
                            .get_or_insert_with(|| insn.args.iter().any(copies.constant_input))
                    {
                        self.add(dest, input);
                        pending.push((dest, input));
                    }
                    if !copies.explicit(input) {
                        if normal && input.reg_num == dest.reg_num && required.contains(&input) {
                            forwards.entry(input).or_default().push(dest);
                        }
                        continue;
                    }
                    for &live in self.semantic_edges.get(&input).into_iter().flatten() {
                        if live != dest
                            && live.reg_num == dest.reg_num
                            && (copies.inputs.binary_search(&live).is_ok()
                                || copies.replayed.contains(&live))
                        {
                            Self::insert_pair(&mut self.hard_edges, dest, live);
                            pending.push((dest, live));
                        }
                    }
                }
            }
        }
        // Fallthrough can feed successive merges without another physical
        // write. A later copy of the same updated value cannot take back the
        // slot of an input or replayed test while it still needs the old value.
        let mut seen = BTreeSet::new();
        while let Some((value, input)) = pending.pop() {
            if !seen.insert((value, input)) {
                continue;
            }
            for &next in forwards.get(&value).into_iter().flatten() {
                if next == input {
                    continue;
                }
                self.add(next, input);
                pending.push((next, input));
            }
        }
        for &guard in &copies.replayed {
            self.require_distinct(guard, |other| materialized.contains(&other));
        }
    }

    fn require_distinct(&mut self, value: SsaVar, needs_storage: impl Fn(SsaVar) -> bool) {
        for &other in self.semantic_edges.get(&value).into_iter().flatten() {
            if needs_storage(other) {
                Self::insert_pair(&mut self.hard_edges, value, other);
            }
        }
    }

    pub(super) fn add_exceptional_edge_interference(
        &mut self,
        cfg: &CFG,
        liveness: &SsaLiveness,
        retained: &BTreeSet<SsaVar>,
        arguments: &ContractedEdgeArguments<'_>,
        regions: &crate::ir::RegionGraph,
    ) -> Result<ExceptionalWrites, SourceVariableError> {
        let mut writes = ExceptionalWrites::new();
        for (&successor, block) in &cfg.blocks {
            for phi in block
                .insns
                .iter()
                .filter(|instruction| instruction.insn_type == InsnType::Phi)
            {
                let Some(destination) = phi
                    .result
                    .as_ref()
                    .and_then(SsaVar::from_reg)
                    .filter(|value| retained.contains(value))
                else {
                    continue;
                };
                for argument in arguments.resolve_all(successor, phi)? {
                    if argument.edge_kind != crate::ir::EdgeKind::Exception {
                        continue;
                    }
                    let source = argument
                        .value
                        .explicit()
                        .and_then(InsnArg::as_register)
                        .and_then(SsaVar::from_reg);
                    for predecessor in argument.copy_predecessors(cfg, regions) {
                        let mut live_values =
                            liveness.normal_continuation_live(cfg, predecessor)?;
                        if let Some(thrower) = cfg.block(predecessor).and_then(|b| b.terminator()) {
                            live_values.extend(InstructionUses::collect(thrower));
                            if thrower.id.is_valid() {
                                writes
                                    .entry(thrower.id)
                                    .or_default()
                                    .push((destination, source));
                            }
                        }
                        for live in live_values {
                            if live != destination && Some(live) != source {
                                self.add(destination, live);
                            }
                        }
                    }
                }
            }
        }
        Ok(writes)
    }

    fn same_group(groups: Option<&Groups>, left: SsaVar, right: SsaVar) -> bool {
        groups.is_none_or(|groups| {
            groups
                .get(&left)
                .is_some_and(|group| groups.get(&right) == Some(group))
        })
    }

    fn insert_pair(edges: &mut Edges, left: SsaVar, right: SsaVar) {
        edges.entry(left).or_default().insert(right);
        edges.entry(right).or_default().insert(left);
    }

    fn add(&mut self, left: SsaVar, right: SsaVar) {
        if Self::same_group(self.groups.as_ref(), left, right) {
            Self::insert_pair(&mut self.hard_edges, left, right);
        }
    }

    fn add_semantic(&mut self, left: SsaVar, right: SsaVar) {
        if Self::same_group(self.groups.as_ref(), left, right) {
            Self::insert_pair(&mut self.semantic_edges, left, right);
        }
    }

    fn add_clique(
        groups: Option<&Groups>,
        edges: &mut Edges,
        mut values: impl Iterator<Item = SsaVar> + Clone,
    ) {
        // Short operand lists need no scratch table. Wide live-in sets can
        // contain many independent components: enumerate only pairs that
        // a candidate union could ever bring into the same source variable.
        if let Some(groups) = groups.filter(|_| {
            let (min, max) = values.size_hint();
            min > 8 || max.is_none_or(|n| n > 8) && values.clone().nth(8).is_some()
        }) {
            let mut members =
                foldhash::HashMap::<SsaVar, smallvec::SmallVec<[SsaVar; 4]>>::default();
            for value in values {
                if let Some(&group) = groups.get(&value) {
                    let peers = members.entry(group).or_default();
                    for &peer in peers.iter() {
                        Self::insert_pair(edges, peer, value);
                    }
                    peers.push(value);
                }
            }
        } else {
            while let Some(left) = values.next() {
                for right in values.clone() {
                    if Self::same_group(groups, left, right) {
                        Self::insert_pair(edges, left, right);
                    }
                }
            }
        }
    }
}

struct JointReturnReads<'a> {
    graph: &'a mut InterferenceGraph,
    materialized: BTreeSet<SsaVar>,
}

impl SemanticVisitor for JointReturnReads<'_> {
    fn visits_values(&self) -> bool {
        false
    }

    fn enter_node(&mut self, node: &SemanticNode) {
        let SemanticNode::Leave(leave) = node else {
            return;
        };
        let crate::ir::SemanticLeaveKind::Return(Some(expression)) = &leave.kind else {
            return;
        };
        if leave.condition.is_some() {
            return;
        }
        let mut reads = BTreeMap::<_, BTreeSet<_>>::new();
        let mut operands = smallvec::SmallVec::<[&SemanticExpression; 4]>::new();
        operands.push(expression);
        while let Some(value) = operands.pop() {
            match value {
                SemanticExpression::Register(register) => {
                    if let Some(value) = SsaVar::from_reg(register) {
                        if self.materialized.contains(&value) {
                            reads.entry(value.reg_num).or_default().insert(value);
                        }
                    }
                }
                SemanticExpression::Literal(_) => {}
                SemanticExpression::Operation(operation) => {
                    operands.extend(operation.operands().iter());
                    operands.extend(operation.compound_target());
                }
                // Keep the unconditional siblings. The alternatives of a
                // select need not coexist and can share storage.
                SemanticExpression::Select { .. } => {}
            }
        }
        for versions in reads.values() {
            InterferenceGraph::add_clique(
                self.graph.groups.as_ref(),
                &mut self.graph.hard_edges,
                versions.iter().copied(),
            );
        }
    }
}

#[derive(Default)]
struct SemanticSiteFacts {
    loop_header: Option<BlockId>,
    at_loop_entry: bool,
    throwers: smallvec::SmallVec<[InstructionId; 1]>,
    uses: BTreeSet<SsaVar>,
    definitions: BTreeSet<SsaVar>,
    blocks: BTreeSet<BlockId>,
}

/// Reads introduced by recovery can outlive their physical register
/// ranges. Edge writes remain implicit until Phi lowering. A dominating
/// join can already hold a value when another selection starts.
pub(super) struct CopyLiveness<'a> {
    pub(super) cfg: &'a CFG,
    pub(super) statements: &'a BTreeSet<SsaVar>,
    pub(super) inputs: &'a [SsaVar],
    pub(super) constant_input: &'a dyn Fn(&InsnArg) -> bool,
    pub(super) defined_on_entry: &'a dyn Fn(SsaVar, BlockId) -> bool,
    pub(super) replayed: BTreeSet<SsaVar>,
    pub(super) exceptional: ExceptionalWrites,
}

impl<'a> CopyLiveness<'a> {
    fn explicit(&self, value: SsaVar) -> bool {
        self.statements.contains(&value) || self.inputs.binary_search(&value).is_ok()
    }

    #[cfg(test)]
    fn empty(cfg: &'a CFG) -> Self {
        static EMPTY: BTreeSet<SsaVar> = BTreeSet::new();
        Self {
            cfg,
            statements: &EMPTY,
            inputs: &[],
            constant_input: &|_| false,
            defined_on_entry: &|_, _| false,
            replayed: BTreeSet::new(),
            exceptional: BTreeMap::new(),
        }
    }
}

impl SemanticSiteFacts {
    // A loop-carried value is defined again on every entry, even though
    // its copies have not yet been inserted in the semantic tree. A use
    // next time around does not keep the old value live past a write.
    fn starts_iteration(&self, value: SsaVar, copies: &CopyLiveness<'_>) -> bool {
        self.at_loop_entry
            && !copies.explicit(value)
            && self
                .loop_header
                .and_then(|id| copies.cfg.block(id))
                .is_some_and(|block| {
                    block
                        .insns
                        .iter()
                        .take_while(|i| i.insn_type == InsnType::Phi)
                        .any(|i| i.result.as_ref().and_then(SsaVar::from_reg) == Some(value))
                })
    }

    // Exceptional Phi copies are placed before a potentially throwing
    // expression, so its operands and all values still live before that
    // occurrence must survive those writes, including recovered predicates
    // that do not occur at this location in the original CFG.
    fn protect_live(&self, live: SsaVar, copies: &CopyLiveness<'_>, graph: &mut InterferenceGraph) {
        if !copies.explicit(live) {
            return;
        }
        // A carried Phi writes on each backedge, even if no statement
        // in the loop explicitly writes the original input register.
        if let Some(block) = self.loop_header.and_then(|header| copies.cfg.block(header)) {
            for phi in block
                .insns
                .iter()
                .take_while(|i| i.insn_type == InsnType::Phi)
            {
                if let Some(result) = phi.result.as_ref().and_then(SsaVar::from_reg) {
                    if live.reg_num == result.reg_num && live != result {
                        graph.add(live, result);
                    }
                }
            }
        }
        for thrower in &self.throwers {
            for &(dest, source) in copies.exceptional.get(thrower).into_iter().flatten() {
                if live != dest && Some(live) != source {
                    graph.add(dest, live);
                }
            }
        }
    }
}

struct SemanticLiveness {
    sites: BTreeMap<SemanticSiteId, SemanticSiteFacts>,
}

enum SemanticPointDefinitions<'a> {
    Before(&'a SemanticSiteFacts),
    After(&'a BTreeSet<SsaVar>),
    None,
}

impl SemanticLiveness {
    fn analyze(
        root: &SemanticNode,
        retained: &BTreeSet<SsaVar>,
        copies: &CopyLiveness<'_>,
        interference: &mut InterferenceGraph,
        flow: impl FnOnce() -> std::sync::Arc<SemanticFlowGraph>,
    ) -> Result<Self, SourceVariableError> {
        let sites =
            SemanticSiteCollector::new(retained, interference.has_candidates()).collect(root)?;
        let flow = flow();
        if !flow.is_complete() {
            return Err(SourceVariableError::IncompleteSemanticFlow);
        }
        let sites = match sites {
            SiteRecords::Facts(facts) => facts,
            SiteRecords::Identities(mut ids) => {
                ids.sort_unstable();
                if !flow.before_sites_known(&ids) {
                    return Err(SourceVariableError::MissingSemanticSite("flow point"));
                }
                return Ok(Self {
                    sites: BTreeMap::new(),
                });
            }
        };
        for facts in sites.values() {
            InterferenceGraph::add_clique(
                interference.groups.as_ref(),
                &mut interference.semantic_edges,
                facts.uses.iter().copied(),
            );
        }
        if let Some(points) = flow.reverse_linear_points() {
            let mut live = BTreeSet::new();
            for point in points {
                match point {
                    SemanticFlowPoint::Before(site) => {
                        let facts = sites
                            .get(&site)
                            .ok_or(SourceVariableError::MissingSemanticSite("flow point"))?;
                        // A statement can both read and define a name. Its
                        // incoming uses survive the kill of its outgoing value.
                        for definition in &facts.definitions {
                            live.remove(definition);
                        }
                        live.extend(
                            facts
                                .uses
                                .iter()
                                .copied()
                                .filter(|&value| interference.participates(value)),
                        );
                        if facts.loop_header.is_some() || !facts.throwers.is_empty() {
                            for &value in &live {
                                facts.protect_live(value, copies, interference);
                            }
                        }
                    }
                    SemanticFlowPoint::After(site) => {
                        if let Some(facts) = sites.get(&site) {
                            for &definition in &facts.definitions {
                                if !interference.participates(definition) {
                                    continue;
                                }
                                for &other in &live {
                                    if other != definition {
                                        interference.add_semantic(definition, other);
                                    }
                                }
                            }
                        }
                    }
                    SemanticFlowPoint::Synthetic(_) => {}
                }
            }
            return Ok(Self { sites });
        }
        let points = flow.index();
        let mut definitions = Vec::with_capacity(points.len());
        let mut uses = BTreeMap::<SsaVar, Vec<usize>>::new();
        for index in 0..points.len() {
            let point = points.point(index);
            definitions.push(match point {
                SemanticFlowPoint::Before(site) => {
                    let facts = sites
                        .get(&site)
                        .ok_or(SourceVariableError::MissingSemanticSite("flow point"))?;
                    for &value in &facts.uses {
                        if interference.participates(value) {
                            uses.entry(value).or_default().push(index);
                        }
                    }
                    SemanticPointDefinitions::Before(facts)
                }
                SemanticFlowPoint::After(site) => sites
                    .get(&site)
                    .map_or(SemanticPointDefinitions::None, |facts| {
                        SemanticPointDefinitions::After(&facts.definitions)
                    }),
                SemanticFlowPoint::Synthetic(_) => SemanticPointDefinitions::None,
            });
        }
        // Each use makes one SSA value live backward until its definition. All
        // uses seed the search, including a use at a site that also defines
        // the value. A live After point contributes exactly the interference
        // edges with the definitions at that occurrence.
        let mut visited = vec![usize::MAX; definitions.len()];
        let mut pending = Vec::new();
        for (stamp, (value, starts)) in uses.into_iter().enumerate() {
            for index in starts {
                visited[index] = stamp;
                pending.push(index);
            }
            while let Some(index) = pending.pop() {
                if let SemanticPointDefinitions::Before(facts) = definitions[index] {
                    if facts.loop_header.is_some() || !facts.throwers.is_empty() {
                        facts.protect_live(value, copies, interference);
                    }
                    if facts.starts_iteration(value, copies) {
                        continue;
                    }
                }
                if let SemanticPointDefinitions::After(defs) = definitions[index] {
                    for &definition in defs {
                        if definition != value {
                            interference.add_semantic(definition, value);
                        }
                    }
                }
                for predecessor in points.predecessors(index) {
                    if visited[predecessor] == stamp {
                        continue;
                    }
                    visited[predecessor] = stamp;
                    if !matches!(definitions[predecessor], SemanticPointDefinitions::Before(facts) if facts.definitions.contains(&value))
                    {
                        pending.push(predecessor);
                    }
                }
            }
        }
        Ok(Self { sites })
    }

    fn add_recovered_phi_interference(
        &self,
        copies: &CopyLiveness<'_>,
        required_phis: &BTreeSet<SsaVar>,
        graph: &mut InterferenceGraph,
    ) {
        if required_phis.is_empty() || !graph.has_candidates() {
            return;
        }
        #[derive(Default)]
        struct RecoveredBlock {
            uses: BTreeSet<SsaVar>,
            captures: BTreeSet<(SsaVar, Option<SsaVar>)>,
        }
        let mut blocks = BTreeMap::<BlockId, RecoveredBlock>::new();
        for facts in self.sites.values() {
            for &block in &facts.blocks {
                let recovered = blocks.entry(block).or_default();
                recovered.uses.extend(facts.uses.iter().copied());
                if !facts.throwers.is_empty()
                    && facts
                        .definitions
                        .iter()
                        .any(|&value| (copies.defined_on_entry)(value, block))
                {
                    for thrower in &facts.throwers {
                        if let Some(writes) = copies.exceptional.get(thrower) {
                            recovered.captures.extend(writes.iter().copied());
                        }
                    }
                }
            }
        }

        for (block, RecoveredBlock { uses, captures }) in blocks {
            let Some(body) = copies.cfg.block(block) else {
                continue;
            };
            for phi in body
                .insns
                .iter()
                .filter(|instruction| instruction.insn_type == InsnType::Phi)
            {
                let Some(result) = phi.result.as_ref().and_then(SsaVar::from_reg) else {
                    continue;
                };
                if !required_phis.contains(&result) || !graph.participates(result) {
                    continue;
                }
                // An invoke moved into one arm of a selection captures
                // its catch inputs before the whole selection. Other
                // joins here already hold their incoming values, even
                // when they feed only a later Phi.
                for &(dest, source) in &captures {
                    if result != dest && Some(result) != source {
                        graph.add(dest, result);
                    }
                }
                let inputs = phi
                    .args
                    .iter()
                    .filter_map(InsnArg::as_register)
                    .filter_map(SsaVar::from_reg)
                    .collect::<BTreeSet<_>>();
                // Value recovery can synthesize a use of a pre-Phi SSA value
                // in a statement originating in the Phi block. The CFG never
                // contained that use, so physical liveness alone would allow
                // the Phi result to share its source variable and its edge
                // copy would overwrite the old value before the recovered
                // expression reads it.
                for usage in uses
                    .intersection(&inputs)
                    .copied()
                    .filter(|usage| *usage != result)
                {
                    graph.add(result, usage);
                }
            }
        }
    }
}

// Site validation is required even when there are no names to coalesce.
// Only an interference query consumes the definitions and reads at each site.
enum SiteRecords {
    Identities(smallvec::SmallVec<[SemanticSiteId; 8]>),
    Facts(BTreeMap<SemanticSiteId, SemanticSiteFacts>),
}

struct SemanticSiteCollector<'a> {
    retained: &'a BTreeSet<SsaVar>,
    sites: SiteRecords,
}

impl<'a> SemanticSiteCollector<'a> {
    fn new(retained: &'a BTreeSet<SsaVar>, with_facts: bool) -> Self {
        let sites = if with_facts {
            SiteRecords::Facts(BTreeMap::new())
        } else {
            SiteRecords::Identities(Default::default())
        };
        Self { retained, sites }
    }

    fn collect(mut self, root: &SemanticNode) -> Result<SiteRecords, SourceVariableError> {
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            match node {
                SemanticNode::Empty => {}
                SemanticNode::BasicBlock(block) => {
                    for statement in &block.statements {
                        self.record_statement(statement)?;
                    }
                }
                SemanticNode::Sequence(children) => pending.extend(children),
                SemanticNode::If {
                    condition,
                    then_node,
                    else_node,
                } => {
                    self.record_predicate(condition.site, condition)?;
                    pending.push(then_node);
                    pending.extend(else_node.as_deref());
                }
                SemanticNode::Loop {
                    test,
                    body,
                    header,
                    kind,
                    ..
                } => {
                    self.record_predicate(test.condition.site, &test.condition)?;
                    let entry = if *kind == crate::ir::SemanticLoopKind::PreTested {
                        match test.setup.as_ref() {
                            SemanticNode::Empty => test.condition.site,
                            SemanticNode::BasicBlock(block) => block
                                .statements
                                .first()
                                .map_or(test.condition.site, |statement| statement.site),
                            _ => None,
                        }
                    } else {
                        None
                    };
                    if let (SiteRecords::Facts(sites), Some(site)) =
                        (&mut self.sites, entry.or(test.condition.site))
                    {
                        let facts = sites.entry(site).or_default();
                        facts.loop_header = *header;
                        facts.at_loop_entry = entry.is_some();
                    }
                    pending.push(&test.setup);
                    pending.push(body);
                }
                SemanticNode::For {
                    init,
                    condition,
                    update,
                    body,
                    ..
                } => {
                    self.record_statement(init)?;
                    self.record_predicate(condition.site, condition)?;
                    self.record_statement(update)?;
                    pending.push(body);
                }
                SemanticNode::ForEach {
                    variable,
                    iterable,
                    body,
                    ..
                } => {
                    self.record_expression(iterable.site, iterable)?;
                    if let (SiteRecords::Facts(sites), Some(site), Some(value)) =
                        (&mut self.sites, iterable.site, SsaVar::from_reg(variable))
                    {
                        sites.entry(site).or_default().definitions.insert(value);
                    }
                    pending.push(body);
                }
                SemanticNode::Switch {
                    selector, cases, ..
                } => {
                    self.record_expression(selector.site, selector)?;
                    pending.extend(cases.iter().map(|case| &case.body));
                }
                SemanticNode::Try {
                    body,
                    catches,
                    finally,
                    ..
                } => {
                    pending.push(body);
                    pending.extend(catches.iter().map(|catch| &catch.body));
                    if let Some(finally) = finally {
                        pending.push(&finally.body);
                    }
                }
                SemanticNode::Synchronized { lock, body, .. } => {
                    self.record_expression(lock.site, lock)?;
                    pending.push(body);
                }
                SemanticNode::Label { body, .. } => pending.push(body),
                SemanticNode::Leave(leave) => {
                    let site = leave
                        .site
                        .ok_or(SourceVariableError::MissingSemanticSite("leave"))?;
                    let Some(mut reader) = self.reads(site) else {
                        continue;
                    };
                    if let Some(condition) = &leave.condition {
                        reader.visit_predicate(condition);
                    }
                    if let Some(value) = leave.value() {
                        reader.visit_expression(value);
                    }
                }
            }
        }
        Ok(self.sites)
    }

    fn record_statement(
        &mut self,
        statement: &SemanticStatement,
    ) -> Result<(), SourceVariableError> {
        let site = statement
            .site
            .ok_or(SourceVariableError::MissingSemanticSite("statement"))?;
        let retained = self.retained;
        let Some(facts) = self.site(site) else {
            return Ok(());
        };
        if let Some(origin) = &statement.origin {
            facts.blocks.insert(origin.block);
        }
        if let Some(result) = statement.result().and_then(SsaVar::from_reg) {
            facts.definitions.insert(result);
        }
        RetainedReads { retained, facts }.visit_statement(statement);
        Ok(())
    }

    fn record_predicate(
        &mut self,
        site: Option<SemanticSiteId>,
        predicate: &SemanticPredicate,
    ) -> Result<(), SourceVariableError> {
        let site = site.ok_or(SourceVariableError::MissingSemanticSite("predicate"))?;
        if let Some(mut reads) = self.reads(site) {
            reads.visit_predicate(predicate);
        }
        Ok(())
    }

    fn record_expression(
        &mut self,
        site: Option<SemanticSiteId>,
        expression: &SemanticExpression,
    ) -> Result<(), SourceVariableError> {
        let site = site.ok_or(SourceVariableError::MissingSemanticSite("expression"))?;
        if let Some(mut reads) = self.reads(site) {
            reads.visit_expression(expression);
        }
        Ok(())
    }

    fn reads(&mut self, site: SemanticSiteId) -> Option<RetainedReads<'_>> {
        let retained = self.retained;
        Some(RetainedReads {
            retained,
            facts: self.site(site)?,
        })
    }

    fn site(&mut self, site: SemanticSiteId) -> Option<&mut SemanticSiteFacts> {
        match &mut self.sites {
            SiteRecords::Identities(ids) => {
                ids.push(site);
                None
            }
            SiteRecords::Facts(sites) => Some(sites.entry(site).or_default()),
        }
    }
}

struct RetainedReads<'a> {
    retained: &'a BTreeSet<SsaVar>,
    facts: &'a mut SemanticSiteFacts,
}

impl SemanticVisitor for RetainedReads<'_> {
    fn enter_operation(&mut self, operation: &crate::ir::SemanticOperation) {
        if operation.id.is_valid() && operation.direct_effects().may_throw() {
            self.facts.throwers.push(operation.id);
        }
    }

    fn visit_register(&mut self, register: &RegisterArg) {
        if let Some(value) = SsaVar::from_reg(register) {
            if self.retained.contains(&value) {
                self.facts.uses.insert(value);
            }
        }
    }
}

pub(super) struct ClassInterference {
    hard_edges: Edges,
    semantic_edges: Edges,
}

impl ClassInterference {
    /// The allocator creates one class per SSA name. The original symmetric
    /// edges therefore already refer to class roots. Keep names introduced by
    /// the structured body, including those without a CFG declaration.
    pub(super) fn from_singletons(
        interference: InterferenceGraph,
        classes: &mut SsaClasses,
    ) -> Self {
        for &value in interference
            .hard_edges
            .keys()
            .chain(interference.semantic_edges.keys())
        {
            classes.root(value);
        }
        Self {
            hard_edges: interference.hard_edges,
            semantic_edges: interference.semantic_edges,
        }
    }

    pub(super) fn interferes(&self, left: SsaVar, right: SsaVar) -> bool {
        self.hard_interferes(left, right)
            || self
                .semantic_edges
                .get(&left)
                .is_some_and(|neighbors| neighbors.contains(&right))
    }

    pub(super) fn hard_interferes(&self, left: SsaVar, right: SsaVar) -> bool {
        self.hard_edges
            .get(&left)
            .is_some_and(|neighbors| neighbors.contains(&right))
    }

    pub(super) fn merge(&mut self, root: SsaVar, absorbed: SsaVar) {
        Self::merge_edges(&mut self.hard_edges, root, absorbed);
        Self::merge_edges(&mut self.semantic_edges, root, absorbed);
    }

    fn merge_edges(edges: &mut Edges, root: SsaVar, absorbed: SsaVar) {
        let Some(mut neighbors) = edges.remove(&absorbed) else {
            return;
        };
        neighbors.remove(&root);
        neighbors.remove(&absorbed);
        for neighbor in &neighbors {
            let adjacent = edges.entry(*neighbor).or_default();
            adjacent.remove(&absorbed);
            adjacent.insert(root);
        }
        let adjacent = edges.entry(root).or_default();
        adjacent.remove(&absorbed);
        adjacent.extend(neighbors);
    }
}

#[derive(Default)]
pub(super) struct InstructionUses {
    values: smallvec::SmallVec<[SsaVar; 4]>,
}

impl InstructionUses {
    pub(super) fn collect(instruction: &InsnNode) -> smallvec::SmallVec<[SsaVar; 4]> {
        let mut uses = Self::default();
        if instruction.insn_type == InsnType::Constructor {
            for argument in instruction.args.get(1..).unwrap_or_default() {
                InstructionTree::visit_arg(argument, &mut uses);
            }
            if let Some(target) = &instruction.payload.compound_target {
                InstructionTree::visit_arg(target, &mut uses);
            }
        } else {
            InstructionTree::visit_args(instruction, &mut uses);
        }
        uses.values.sort_unstable();
        uses.values.dedup();
        uses.values
    }
}

impl InstructionVisitor for InstructionUses {
    fn visit_register(&mut self, register: &RegisterArg) {
        self.values.extend(SsaVar::from_reg(register));
    }
}

#[cfg(test)]
mod tests {
    use super::{InterferenceGraph, SsaLiveness};
    use crate::ir::{analysis::SsaVar, ArgType, Block, IfOp, InsnArg, InsnNode, RegisterArg, CFG};
    use std::collections::BTreeSet;

    #[test]
    fn simultaneous_operands_interfere_without_local_definitions() {
        let left = SsaVar::new(0, 0);
        let right = SsaVar::new(1, 0);
        let mut block = Block::new(0u32);
        block.push(InsnNode::if_cmp(
            IfOp::Ne,
            InsnArg::reg_ssa(0, 0, ArgType::INT),
            InsnArg::reg_ssa(1, 0, ArgType::INT),
            0,
        ));
        let mut cfg = CFG::new("simultaneous-inputs");
        cfg.add_block(block);

        let retained = BTreeSet::from([left, right]);
        let liveness = SsaLiveness::analyze(&cfg, &retained).unwrap();
        let interference = InterferenceGraph::default()
            .build(
                &crate::ir::SemanticNode::Empty,
                &liveness,
                &retained,
                &BTreeSet::new(),
                &super::CopyLiveness::empty(&cfg),
                || {
                    std::sync::Arc::new(crate::ir::analysis::SemanticFlowGraph::analyze(
                        &crate::ir::SemanticNode::Empty,
                    ))
                },
            )
            .unwrap();

        assert!(interference
            .hard_edges
            .get(&left)
            .is_some_and(|neighbors| neighbors.contains(&right)));
    }

    #[test]
    fn recovered_same_block_use_interferes_with_required_phi_result() {
        use crate::ir::{
            BlockId, InstructionId, SemanticBlock, SemanticNode, SemanticSiteNumbering,
            SemanticStatement, StatementOrigin,
        };

        let predecessor = BlockId::new(0);
        let join = BlockId::new(1);
        let old = RegisterArg::new_ssa(0, 0, ArgType::INT);
        let unrelated = RegisterArg::new_ssa(2, 0, ArgType::INT);
        let phi_result = RegisterArg::new_ssa(0, 1, ArgType::INT);
        let old_value = SsaVar::from_reg(&old).unwrap();
        let unrelated_value = SsaVar::from_reg(&unrelated).unwrap();
        let phi_value = SsaVar::from_reg(&phi_result).unwrap();

        let mut predecessor_block = Block::new(predecessor);
        predecessor_block.push(InsnNode::const_value(old.clone(), 0));
        predecessor_block.push(InsnNode::const_value(unrelated.clone(), 1));
        let mut join_block = Block::new(join);
        join_block.push(InsnNode::phi(
            phi_result,
            vec![(predecessor.raw(), InsnArg::Reg(old.clone()))],
        ));
        let mut cfg = CFG::new("recovered-phi-use");
        cfg.entry = predecessor;
        cfg.add_block(predecessor_block);
        cfg.add_block(join_block);
        cfg.add_edge(predecessor, join, crate::ir::EdgeKind::Normal);

        let mut statement = SemanticStatement::instruction(InsnNode::mov(
            RegisterArg::new_ssa(1, 0, ArgType::INT),
            InsnArg::Reg(old),
        ))
        .unwrap();
        statement.origin = Some(StatementOrigin {
            block: join,
            instruction: InstructionId::new(0),
        });
        let mut unrelated_statement = SemanticStatement::instruction(InsnNode::mov(
            RegisterArg::new_ssa(3, 0, ArgType::INT),
            InsnArg::Reg(unrelated),
        ))
        .unwrap();
        unrelated_statement.origin = Some(StatementOrigin {
            block: join,
            instruction: InstructionId::new(0),
        });
        let mut semantic = SemanticNode::BasicBlock(SemanticBlock {
            id: join,
            statements: vec![statement, unrelated_statement],
        });
        SemanticSiteNumbering::assign(&mut semantic).unwrap();

        let retained = BTreeSet::from([old_value, unrelated_value, phi_value]);
        let liveness = SsaLiveness::analyze(&cfg, &retained).unwrap();
        let interference = InterferenceGraph::default()
            .build(
                &semantic,
                &liveness,
                &retained,
                &BTreeSet::from([phi_value]),
                &super::CopyLiveness::empty(&cfg),
                || std::sync::Arc::new(crate::ir::analysis::SemanticFlowGraph::analyze(&semantic)),
            )
            .unwrap();

        assert!(interference
            .hard_edges
            .get(&phi_value)
            .is_some_and(|neighbors| neighbors.contains(&old_value)));
        assert!(!interference
            .hard_edges
            .get(&phi_value)
            .is_some_and(|neighbors| neighbors.contains(&unrelated_value)));
    }
}

#[cfg(test)]
#[path = "../../../../tests/internal/linear_semantic_liveness.rs"]
mod linear_semantic_liveness;

#[cfg(test)]
#[path = "../../../../tests/internal/ssa_live_words.rs"]
mod ssa_live_words;
