//! Sparse SSA value recovery over structured semantic IR.
//!
//! Value identity comes from SSA, scheduling legality comes from control
//! domains and the effect model, and every transformation consumes facts from one
//! value-flow graph.

use std::collections::{BTreeMap, BTreeSet};

mod constant;
mod domain;
mod flow;
mod initialization;
mod loops;
mod numbering;
mod predicate_regions;
mod schedule;
mod source;
mod ssa_constants;

use crate::analysis::SemanticTransform;
use crate::ir::analysis::{DominanceError, SsaVar};
use crate::ir::{
    BlockId, SemanticFoldError, SemanticMethod, SourceVariableContext, SsaSemantics,
    ValueSemantics, CFG,
};

pub use domain::DomainError;
use flow::{
    GatedControlFlow, PhiExpressionPlacement, RecoveryMode, ValueAction, ValueFlowGraph,
    ValueIdentity, ValuePlan,
};
use schedule::ValueSchedule;
use ssa_constants::SparseConstantPropagation;

/// Alias walks usually end at the next definition. Longer walks retain an
/// ordered set for cycle detection without making their lookup quadratic.
#[derive(Default)]
struct AliasPath {
    first: smallvec::SmallVec<[SsaVar; 4]>,
    rest: BTreeSet<SsaVar>,
}

impl AliasPath {
    fn insert(&mut self, value: SsaVar) -> bool {
        if self.first.contains(&value) {
            return false;
        }
        if self.first.len() < self.first.inline_size() {
            self.first.push(value);
            true
        } else {
            self.rest.insert(value)
        }
    }
}

#[derive(Debug)]
pub struct ValueRecovery {
    gated_control: GatedControlFlow,
    ssa_constants: BTreeMap<SsaVar, crate::ir::InsnArg>,
    source_bindings: BTreeSet<SsaVar>,
    diagnostics: crate::ir::ValueRecoveryDiagnostics,
    source_flow_cache: source::SourceFlowCache,
}

#[derive(Debug, Clone)]
pub enum ValueRecoveryError {
    DuplicateDefinition(SsaVar),
    UnknownValue(SsaVar),
    ScopeUnderflow,
    ScopeKindMismatch,
    UnclosedScope,
    SourceEvaluation(crate::ir::analysis::SourceEvaluationError),
    MissingReplacement(SsaVar),
    MissingDependency(SsaVar),
    MissingPhiPlacement(BlockId),
    IncompleteSemanticFlow,
    MissingSemanticSite,
    MissingDefinitionSite(SsaVar),
    MissingUsePoint(SsaVar),
    MissingReachingFact {
        value: SsaVar,
        point: crate::ir::analysis::SemanticFlowPoint,
    },
    Dominance(DominanceError),
    ControlDomain(DomainError),
    SemanticTransform(SemanticFoldError),
    InstructionTree(crate::ir::InstructionTreeError),
}

impl std::fmt::Display for ValueRecoveryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DuplicateDefinition(value) => {
                write!(formatter, "semantic IR defines {value:?} more than once")
            }
            Self::UnknownValue(value) => {
                write!(formatter, "semantic IR references unknown {value:?}")
            }
            Self::ScopeUnderflow => formatter.write_str("value-flow scope stack underflow"),
            Self::ScopeKindMismatch => formatter.write_str("value-flow scope kind mismatch"),
            Self::UnclosedScope => formatter.write_str("value-flow scope stack is not empty"),
            Self::SourceEvaluation(source) => {
                write!(formatter, "source evaluation failed: {source}")
            }
            Self::MissingReplacement(value) => {
                write!(formatter, "replacement graph is missing {value:?}")
            }
            Self::MissingDependency(value) => {
                write!(formatter, "replacement dependency is missing {value:?}")
            }
            Self::MissingPhiPlacement(block) => {
                write!(
                    formatter,
                    "gated Phi expression has no semantic block {block}"
                )
            }
            Self::IncompleteSemanticFlow => {
                formatter.write_str("semantic control graph has unresolved transfers")
            }
            Self::MissingSemanticSite => {
                formatter.write_str("semantic value fact has no numbered site")
            }
            Self::MissingDefinitionSite(value) => {
                write!(
                    formatter,
                    "definition of {value:?} has no numbered semantic site"
                )
            }
            Self::MissingUsePoint(value) => {
                write!(formatter, "use of {value:?} has no semantic flow point")
            }
            Self::MissingReachingFact { value, point } => {
                write!(
                    formatter,
                    "reaching-definition facts for {value:?} are missing at {point:?}"
                )
            }
            Self::Dominance(source) => write!(formatter, "dominance analysis failed: {source}"),
            Self::ControlDomain(source) => write!(formatter, "control domain failed: {source}"),
            Self::SemanticTransform(source) => {
                write!(formatter, "semantic transform failed: {source}")
            }
            Self::InstructionTree(source) => {
                write!(formatter, "instruction tree transform failed: {source}")
            }
        }
    }
}

impl std::error::Error for ValueRecoveryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Dominance(source) => Some(source),
            Self::ControlDomain(source) => Some(source),
            Self::SourceEvaluation(source) => Some(source),
            Self::SemanticTransform(source) => Some(source),
            Self::InstructionTree(source) => Some(source),
            _ => None,
        }
    }
}

impl From<DomainError> for ValueRecoveryError {
    fn from(source: DomainError) -> Self {
        Self::ControlDomain(source)
    }
}

impl From<DominanceError> for ValueRecoveryError {
    fn from(source: DominanceError) -> Self {
        Self::Dominance(source)
    }
}

impl From<SemanticFoldError> for ValueRecoveryError {
    fn from(source: SemanticFoldError) -> Self {
        Self::SemanticTransform(source)
    }
}

impl From<crate::ir::InstructionTreeError> for ValueRecoveryError {
    fn from(source: crate::ir::InstructionTreeError) -> Self {
        Self::InstructionTree(source)
    }
}

impl From<crate::ir::analysis::SourceEvaluationError> for ValueRecoveryError {
    fn from(source: crate::ir::analysis::SourceEvaluationError) -> Self {
        Self::SourceEvaluation(source)
    }
}

impl ValueRecovery {
    pub fn new(cfg: &CFG) -> Result<Self, ValueRecoveryError> {
        Ok(Self::from_gated_control(
            cfg,
            GatedControlFlow::analyze(cfg)?,
            None,
        ))
    }

    pub(crate) fn from_structured(cfg: &CFG, method: &SemanticMethod<SsaSemantics>) -> Self {
        // Structuring has already analyzed this CFG, including exceptional
        // entry roots. Gated SSA uses the same ordinary-edge projection.
        let (predecessors, dominators) = method.state().regions().control_flow().normal_dominance();
        Self::from_gated_control(
            cfg,
            GatedControlFlow::from_normal_dominance(cfg, predecessors, dominators),
            Some(method.state().regions()),
        )
    }

    fn from_gated_control(
        cfg: &CFG,
        gated_control: GatedControlFlow,
        regions: Option<&crate::ir::RegionGraph>,
    ) -> Self {
        let mut source_flow_cache = source::SourceFlowCache::default();
        let mut projected_snapshots = BTreeSet::new();
        let predecessors = cfg
            .blocks
            .values()
            .flat_map(|block| {
                block
                    .insns
                    .iter()
                    .take_while(|instruction| instruction.insn_type == crate::ir::InsnType::Phi)
            })
            .flat_map(|phi| &phi.payload.phi_edges)
            .filter(|(_, kind)| kind.is_exception())
            .map(|&(block, _)| block)
            .chain(
                regions
                    .into_iter()
                    .flat_map(|regions| regions.cleanup_catch_values().values())
                    .flat_map(|plan| plan.inputs.keys())
                    .filter(|edge| edge.kind.is_exception())
                    .map(|edge| edge.source),
            );
        for predecessor in predecessors {
            if let Some(sources) =
                regions.and_then(|regions| regions.elided_rethrow_sources(cfg, predecessor))
            {
                projected_snapshots.extend(
                    sources
                        .iter()
                        .filter_map(|&source| exceptional_instruction(cfg, source)),
                );
            } else if let Some(site) = exceptional_instruction(cfg, predecessor) {
                source_flow_cache.exceptional_snapshots.insert(site);
            }
        }
        for (&handler, block) in &cfg.blocks {
            for phi in block
                .insns
                .iter()
                .take_while(|instruction| instruction.insn_type == crate::ir::InsnType::Phi)
            {
                let Some(result) = phi.result.as_ref().and_then(SsaVar::from_reg) else {
                    continue;
                };
                for (&(predecessor, kind), argument) in phi.payload.phi_edges.iter().zip(&phi.args)
                {
                    if !kind.is_exception() {
                        continue;
                    }
                    let Some(site) = exceptional_instruction(cfg, predecessor) else {
                        continue;
                    };
                    let Some(value) = argument.as_register().and_then(SsaVar::from_reg) else {
                        continue;
                    };
                    source_flow_cache
                        .exact_snapshots
                        .entry(site)
                        .or_insert_with(|| source::ExceptionSnapshot {
                            coverage: cfg.exception_coverage(predecessor).clone(),
                            inputs: BTreeMap::new(),
                        })
                        .inputs
                        .insert((handler, result), value);
                }
            }
        }
        if let Some(regions) = regions {
            for (&landing, &body) in regions.handler_adapters() {
                if cfg.block(body).is_some_and(|block| {
                    block
                        .insns
                        .iter()
                        .any(|i| i.insn_type == crate::ir::InsnType::Phi)
                }) {
                    projected_snapshots.extend(
                        cfg.predecessors_with_kind(landing)
                            .iter()
                            .filter(|(_, kind)| kind.is_exception())
                            .filter_map(|&(source, _)| exceptional_instruction(cfg, source)),
                    );
                }
            }
            projected_snapshots.extend(
                regions
                    .cleanup_catch_values()
                    .values()
                    .flat_map(|plan| plan.inputs.keys())
                    .filter(|edge| edge.kind.is_exception())
                    .filter_map(|edge| exceptional_instruction(cfg, edge.source)),
            );
        }
        // These sites also observe state projected through cleanup. Their
        // raw handler Phi lanes alone cannot establish a shared prelude.
        for site in projected_snapshots {
            source_flow_cache.exceptional_snapshots.insert(site);
            source_flow_cache.exact_snapshots.remove(&site);
        }
        Self {
            gated_control,
            ssa_constants: SparseConstantPropagation::new(cfg).solve(),
            source_bindings: BTreeSet::new(),
            diagnostics: crate::ir::ValueRecoveryDiagnostics::default(),
            source_flow_cache,
        }
    }

    pub(crate) fn bind_source_inputs(&mut self, cfg: &CFG) {
        self.source_bindings.clear();
        self.source_bindings.extend(
            cfg.this_code_variable()
                .into_iter()
                .chain(cfg.parameter_code_variables().iter().flatten().copied())
                .map(|variable| SsaVar::new(variable, 0)),
        );
    }

    pub fn diagnostics(&self) -> &crate::ir::ValueRecoveryDiagnostics {
        &self.diagnostics
    }

    pub(crate) fn semantic_flow(
        &mut self,
        root: &crate::ir::SemanticNode,
    ) -> std::sync::Arc<crate::ir::analysis::SemanticFlowGraph> {
        self.source_flow_cache.get_or_analyze(root)
    }

    pub fn recover_source<State: SourceVariableContext>(
        &mut self,
        method: &mut SemanticMethod<State>,
    ) -> Result<bool, ValueRecoveryError> {
        source::SourceValueRecovery::recover(
            method,
            RecoveryMode::Full,
            &self.source_bindings,
            &mut self.source_flow_cache,
        )
    }

    pub fn prepare_source<State: SourceVariableContext>(
        &mut self,
        method: &mut SemanticMethod<State>,
    ) -> Result<bool, ValueRecoveryError> {
        source::SourceValueRecovery::recover(
            method,
            RecoveryMode::Structural,
            &self.source_bindings,
            &mut self.source_flow_cache,
        )
    }
}

fn exceptional_instruction(cfg: &CFG, block: BlockId) -> Option<crate::ir::InstructionId> {
    let instruction = cfg.block(block)?.terminator()?;
    (instruction.id.is_valid() && instruction.can_throw()).then_some(instruction.id)
}

impl SemanticTransform<SsaSemantics> for ValueRecovery {
    type Output = ValueSemantics;
    type Error = ValueRecoveryError;

    fn transform(
        &mut self,
        mut method: SemanticMethod<SsaSemantics>,
    ) -> Result<SemanticMethod<Self::Output>, Self::Error> {
        // Without merge inputs there are no gated candidates. The ordinary SSA
        // flow collector below checks this same body before scheduling. Keep
        // the initial specialization pass for pre-existing select expressions,
        // which its empty substitution can still reduce.
        let has_select = ValueSchedule::contains_select(method.body());
        let retained = cleanup_state_values(&method, &self.ssa_constants);
        let catch_state = method
            .state()
            .regions()
            .cleanup_catch_values()
            .iter()
            .flat_map(|(&result, plan)| {
                std::iter::once(result).chain(plan.inputs.values().copied())
            })
            .collect::<BTreeSet<_>>();
        let mut first_plan = None;
        let mut recovered_phis = BTreeSet::new();
        if method.state().values().phis().is_empty() && !has_select {
            self.diagnostics = Default::default();
        } else {
            crate::ir::SemanticSiteNumbering::assign(method.body_mut())?;
            let mut graph = ValueFlowGraph::build_gated(
                method.body(),
                method.state().values(),
                &self.ssa_constants,
                &self.source_flow_cache,
            )?;
            graph.retain_values(catch_state);
            let saturated = graph.proof_budget_exhausted();
            let recovery =
                graph.recover_gated_phis(method.state().values(), &self.gated_control)?;
            self.diagnostics = recovery.diagnostics;
            recovered_phis = recovery.eliminated;
            // Gated recovery reads the collected domains and constructs its own
            // proof arenas. Without a tree rewrite, the first scheduler can use
            // this graph with its ordinary reachability facts attached.
            if recovery.expressions.is_empty()
                && recovery.specializations.is_empty()
                && !has_select
                && graph.proof_budget_exhausted() == saturated
            {
                graph.attach_semantic_flow(method.body(), &self.source_flow_cache);
                first_plan = Some(
                    SsaValueSolver::new(&recovered_phis, &self.ssa_constants, &retained)
                        .plan(graph)?,
                );
            } else {
                drop(graph);
                let placement = PhiExpressionPlacement::new(recovery.expressions);
                recovered_phis.extend(placement.recovered());
                let specialization_actions = recovery
                    .specializations
                    .into_iter()
                    .map(|specialization| ValueAction::ReplaceAt {
                        event: 0,
                        key: specialization.result,
                        replacements: specialization.replacements,
                    })
                    .collect::<Vec<_>>();
                placement.apply(method.body_mut())?;
                let specialization_schedule =
                    ValueSchedule::compile(specialization_actions, ValueIdentity::Ssa)?;
                specialization_schedule.apply(method.body_mut())?;
            }
        }
        let constants = SsaValueSolver::new(&recovered_phis, &self.ssa_constants, &retained)
            .solve(&mut method, &self.source_flow_cache, first_plan)?;
        Ok(method.into_values(constants, recovered_phis))
    }
}

fn cleanup_state_values(
    method: &SemanticMethod<SsaSemantics>,
    constants: &BTreeMap<SsaVar, crate::ir::InsnArg>,
) -> BTreeSet<SsaVar> {
    let regions = method.state().regions();
    let roots = regions
        .cleanup_value_bindings()
        .iter()
        .flat_map(|(handler, normal)| [*handler, *normal])
        .chain(
            regions
                .cleanup_catch_values()
                .values()
                .flat_map(|plan| plan.inputs.values().copied()),
        );
    cleanup_state_closure(roots, method.state().values(), constants)
}

fn cleanup_state_closure(
    roots: impl IntoIterator<Item = SsaVar>,
    graph: &crate::ir::analysis::SsaValueGraph,
    constants: &BTreeMap<SsaVar, crate::ir::InsnArg>,
) -> BTreeSet<SsaVar> {
    // Shared null/zero roots can be inlined, but a cleanup root that is a
    // non-trivial constant (for example a catch-path `-1`) must stay live.
    let mut values = roots
        .into_iter()
        .filter(|value| !trivial_cleanup_constant(constants, *value))
        .collect::<BTreeSet<_>>();
    if values.is_empty() {
        return values;
    }
    let mut pending = values.iter().copied().collect::<Vec<_>>();
    while let Some(value) = pending.pop() {
        let Some(phi) = graph.phi(value) else {
            continue;
        };
        for input in &phi.inputs {
            if !canonical_constant(constants, input.value) && values.insert(input.value) {
                pending.push(input.value);
            }
        }
    }
    values
}

fn canonical_constant(constants: &BTreeMap<SsaVar, crate::ir::InsnArg>, mut value: SsaVar) -> bool {
    let mut visited = BTreeSet::new();
    while visited.insert(value) {
        match constants.get(&value) {
            Some(crate::ir::InsnArg::Reg(register)) => {
                let Some(next) = SsaVar::from_reg(register) else {
                    return false;
                };
                value = next;
            }
            Some(crate::ir::InsnArg::Lit(_)) => return true,
            Some(crate::ir::InsnArg::Wrapped(instruction)) => {
                return matches!(
                    instruction.insn_type,
                    crate::ir::InsnType::Const | crate::ir::InsnType::ConstStr
                );
            }
            None => return false,
        }
    }
    false
}

fn trivial_cleanup_constant(
    constants: &BTreeMap<SsaVar, crate::ir::InsnArg>,
    mut value: SsaVar,
) -> bool {
    let mut visited = BTreeSet::new();
    while visited.insert(value) {
        match constants.get(&value) {
            Some(crate::ir::InsnArg::Reg(register)) => {
                let Some(next) = SsaVar::from_reg(register) else {
                    return false;
                };
                value = next;
            }
            Some(crate::ir::InsnArg::Lit(literal)) => return literal.is_zero(),
            Some(crate::ir::InsnArg::Wrapped(instruction)) => {
                return matches!(
                    instruction.insn_type,
                    crate::ir::InsnType::Const | crate::ir::InsnType::ConstStr
                ) && instruction.args.iter().any(|argument| match argument {
                    crate::ir::InsnArg::Lit(literal) => literal.is_zero(),
                    _ => false,
                });
            }
            None => return false,
        }
    }
    false
}

struct SsaValueSolver<'a> {
    recovered_phis: &'a BTreeSet<SsaVar>,
    constants: &'a BTreeMap<SsaVar, crate::ir::InsnArg>,
    retained_values: &'a BTreeSet<SsaVar>,
}

impl<'a> SsaValueSolver<'a> {
    fn new(
        recovered_phis: &'a BTreeSet<SsaVar>,
        constants: &'a BTreeMap<SsaVar, crate::ir::InsnArg>,
        retained_values: &'a BTreeSet<SsaVar>,
    ) -> Self {
        Self {
            recovered_phis,
            constants,
            retained_values,
        }
    }

    fn plan(&self, mut graph: ValueFlowGraph<'_>) -> Result<ValuePlan, ValueRecoveryError> {
        graph.exclude_phis(self.recovered_phis);
        graph.retain_values(self.retained_values.iter().copied());
        graph.schedule(RecoveryMode::Full)
    }

    fn solve(
        self,
        method: &mut SemanticMethod<SsaSemantics>,
        flow_cache: &source::SourceFlowCache,
        mut first_plan: Option<ValuePlan>,
    ) -> Result<BTreeMap<SsaVar, crate::ir::InsnArg>, ValueRecoveryError> {
        let mut constants = BTreeMap::new();
        loop {
            let mut value_plan = match first_plan.take() {
                Some(plan) => plan,
                None => {
                    crate::ir::SemanticSiteNumbering::assign(method.body_mut())?;
                    ValueFlowGraph::plan_ssa(
                        method.body(),
                        method.state().values(),
                        self.constants,
                        flow_cache,
                        |graph| self.plan(graph),
                    )?
                }
            };
            constants.append(&mut value_plan.constants);
            let changed = value_plan.apply(method.body_mut(), ValueIdentity::Ssa)?;
            if !changed {
                break;
            }
            method.normalize_before_phi_lowering()?;
        }
        // The final plan reads the numbered tree and removed no sites. The
        // gated first plan, when present, has the same numbering guarantee.
        Ok(constants)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::analysis::{PhiInput, PhiMerge};
    use crate::ir::{ArgType, EdgeKind, InsnArg, InstructionId};

    #[test]
    fn cleanup_state_closure_does_not_retain_shared_null_constant() {
        let result = SsaVar::new(1, 26);
        let live_input = SsaVar::new(1, 25);
        let normal = SsaVar::new(12, 3);
        let null = SsaVar::new(1, 8);
        let phis = vec![PhiMerge {
            block: BlockId::new(118),
            instruction: InstructionId::new(0),
            result,
            inputs: vec![
                PhiInput {
                    predecessor: BlockId::new(74),
                    edge_kind: EdgeKind::Normal,
                    value: null,
                },
                PhiInput {
                    predecessor: BlockId::new(117),
                    edge_kind: EdgeKind::Normal,
                    value: live_input,
                },
            ],
        }];
        let constants = BTreeMap::from([(null, InsnArg::lit(0, ArgType::unknown_object()))]);

        assert_eq!(
            cleanup_state_closure(
                [result, normal],
                &crate::ir::analysis::SsaValueGraph::with_phis_for_test(phis),
                &constants
            ),
            BTreeSet::from([result, live_input, normal])
        );
    }

    #[test]
    fn cleanup_state_closure_retains_a_nonzero_constant_root() {
        let catch_result = SsaVar::new(1, 13);
        let normal = SsaVar::new(1, 6);
        let zero = SsaVar::new(1, 0);
        let constants = BTreeMap::from([
            (catch_result, InsnArg::lit(-1, ArgType::INT)),
            (zero, InsnArg::lit(0, ArgType::INT)),
        ]);

        assert_eq!(
            cleanup_state_closure(
                [catch_result, normal, zero],
                &Default::default(),
                &constants
            ),
            BTreeSet::from([catch_result, normal])
        );
    }
}
