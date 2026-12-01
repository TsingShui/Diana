//! Restores switch fallthrough after the entry-edge copies are materialized.

use std::collections::{BTreeMap, BTreeSet};

use crate::ir::semantic::ControlCompletion;
use crate::ir::{
    BlockId, EdgeKind, InsnType, RegionGraph, RegionId, RegionKind, SemanticBlock,
    SemanticExpression, SemanticExpressionFacts, SemanticFoldError, SemanticFolder,
    SemanticLeaveKind, SemanticNode, SemanticOperation, SemanticStatement, SemanticSwitchCase,
    SemanticVisitor, CFG,
};

use super::phi::SplitEdgeBlock;

pub(super) struct SwitchEntryCopies<'a> {
    cfg: &'a CFG,
    regions: &'a RegionGraph,
    facts: SemanticExpressionFacts,
}

impl<'a> SwitchEntryCopies<'a> {
    pub(super) fn apply(
        cfg: &'a CFG,
        regions: &'a RegionGraph,
        root: &mut SemanticNode,
    ) -> Result<(), SemanticFoldError> {
        if !regions
            .tree()
            .regions()
            .any(|region| matches!(region.kind, RegionKind::Switch(_)))
        {
            return Ok(());
        }
        let mut placement = Self {
            cfg,
            regions,
            facts: SemanticExpressionFacts::of_node(root),
        };
        *root = placement.fold_node(std::mem::replace(root, SemanticNode::Empty))?;
        Ok(())
    }

    /// Proves a case reaches another case's underlying entry, bypassing its
    /// synthetic direct-dispatch copy block.
    fn split(
        &self,
        header: BlockId,
        region: RegionId,
        dispatch: &BTreeMap<EdgeKind, Option<BlockId>>,
        left: &SemanticSwitchCase,
        right: &SemanticSwitchCase,
    ) -> Option<usize> {
        let SemanticNode::Sequence(left_nodes) = &left.body else {
            return None;
        };
        let (adapter, shared, right_suffix) = self.entry_copy(header, right)?;

        let split = left_nodes.len().checked_sub(right_suffix.len())?;
        let (prefix, left_suffix) = left_nodes.split_at(split);
        let [SemanticNode::BasicBlock(first), ..] = prefix else {
            return None;
        };
        let Some(SemanticNode::BasicBlock(last)) = prefix.last() else {
            return None;
        };
        if !dispatches_to(dispatch, left, first.id)
            || !dispatches_to(dispatch, right, adapter.id)
            || !self
                .cfg
                .normal_successors(last.id)
                .eq(std::iter::once(shared.id))
        {
            return None;
        }
        if !same_suffix(left_suffix, right_suffix, region) {
            return None;
        }

        let destinations = literal_destinations(&adapter.statements)?;
        let mut overwritten = BTreeSet::new();
        for node in prefix {
            let SemanticNode::BasicBlock(block) = node else {
                return None;
            };
            overwritten.extend(
                block
                    .statements
                    .iter()
                    .filter_map(|statement| statement.result().and_then(|result| result.code_var)),
            );
        }
        let mut shared_facts = SemanticExpressionFacts::default();
        for node in right_suffix {
            shared_facts.visit_node(node);
        }
        // The lifted writes are to local variables observed only in the two
        // identical suffixes. This excludes reads by the selector, another arm,
        // a handler, or code after the switch. The fallthrough prefix overwrites
        // every lifted value before those reads.
        destinations
            .iter()
            .all(|variable| {
                let reads = shared_facts.use_count(*variable);
                reads != 0
                    && overwritten.contains(variable)
                    && reads.checked_mul(2) == Some(self.facts.use_count(*variable))
            })
            .then_some(split)
    }

    fn entry_copy<'case>(
        &self,
        header: BlockId,
        case: &'case SemanticSwitchCase,
    ) -> Option<(
        &'case SemanticBlock,
        &'case SemanticBlock,
        &'case [SemanticNode],
    )> {
        let SemanticNode::Sequence(nodes) = &case.body else {
            return None;
        };
        let [SemanticNode::BasicBlock(adapter), suffix @ ..] = nodes.as_slice() else {
            return None;
        };
        let Some(SemanticNode::BasicBlock(shared)) = suffix.first() else {
            return None;
        };
        let edge = SplitEdgeBlock::analyze(self.cfg, adapter.id)?;
        (edge.source == header && edge.destination == shared.id)
            .then_some((adapter, shared, suffix))
    }

    fn place(
        &self,
        header: BlockId,
        region: RegionId,
        cases: Vec<SemanticSwitchCase>,
        initializers: &mut Vec<SemanticNode>,
    ) -> Vec<SemanticSwitchCase> {
        let mut entries = BTreeMap::new();
        for (index, case) in cases.iter().enumerate().skip(1) {
            if let Some((_, shared, _)) = self.entry_copy(header, case) {
                entries
                    .entry(shared.id)
                    .and_modify(|entry| *entry = None)
                    .or_insert(Some(index));
            }
        }
        if entries.is_empty() {
            return cases;
        }
        let mut dispatch = BTreeMap::new();
        for &(target, kind) in self.cfg.successors_with_kind(header) {
            if kind.is_switch_dispatch() {
                dispatch
                    .entry(kind)
                    .and_modify(|edge| *edge = None)
                    .or_insert(Some(target));
            }
        }

        let mut cases = cases.into_iter().map(Some).collect::<Vec<_>>();
        let mut ordered = Vec::with_capacity(cases.len());
        let mut normal_completion = BTreeMap::new();
        for index in 0..cases.len() {
            let Some(mut left) = cases[index].take() else {
                continue;
            };
            let pair = match &left.body {
                SemanticNode::Sequence(nodes) => nodes.iter().skip(1).find_map(|node| {
                    if let SemanticNode::BasicBlock(block) = node {
                        entries
                            .get(&block.id)
                            .copied()
                            .flatten()
                            .filter(|&right| right > index && cases[right].is_some())
                    } else {
                        None
                    }
                }),
                _ => None,
            };
            let placement = pair.and_then(|right| {
                let split = self.split(header, region, &dispatch, &left, cases[right].as_ref()?)?;
                // Moving a case away from an existing lexical predecessor must
                // preserve its original incoming paths. Earlier placements
                // have already emitted both halves of their pair together.
                if right > index + 1
                    && cases[right - 1].as_ref().is_some_and(|previous| {
                        *normal_completion.entry(right - 1).or_insert_with(|| {
                            ControlCompletion::analyze(&previous.body).can_complete_normally()
                        })
                    })
                {
                    return None;
                }
                Some((right, split))
            });
            if let Some((right, split)) = placement {
                let mut right = cases[right]
                    .take()
                    .expect("placement requires the original case");
                if let (SemanticNode::Sequence(left), SemanticNode::Sequence(right)) =
                    (&mut left.body, &mut right.body)
                {
                    left.truncate(split);
                    initializers.push(right.remove(0));
                }
                ordered.push(left);
                ordered.push(right);
            } else {
                ordered.push(left);
            }
        }
        ordered
    }
}

fn dispatches_to(
    dispatch: &BTreeMap<EdgeKind, Option<BlockId>>,
    case: &SemanticSwitchCase,
    target: BlockId,
) -> bool {
    let mut labels = case
        .values
        .iter()
        .copied()
        .map(EdgeKind::SwitchCase)
        .chain(case.is_default.then_some(EdgeKind::SwitchDefault))
        .peekable();
    labels.peek().is_some() && labels.all(|label| dispatch.get(&label) == Some(&Some(target)))
}

impl SemanticFolder for SwitchEntryCopies<'_> {
    type Error = SemanticFoldError;

    fn finish_node(&mut self, node: SemanticNode) -> Result<SemanticNode, Self::Error> {
        let SemanticNode::Switch {
            region: Some(region),
            selector,
            cases,
        } = node
        else {
            return Ok(node);
        };
        let header = self
            .regions
            .tree()
            .region(region)
            .and_then(|region| region.entry);
        let mut initializers = Vec::new();
        let cases = match header {
            Some(header) => self.place(header, region, cases, &mut initializers),
            None => cases,
        };
        initializers.push(SemanticNode::Switch {
            region: Some(region),
            selector,
            cases,
        });
        Ok(SemanticNode::sequence(initializers))
    }
}

fn literal_destinations(statements: &[SemanticStatement]) -> Option<BTreeSet<u32>> {
    let mut destinations = BTreeSet::new();
    for statement in statements {
        let copy = statement.instruction_ref()?;
        if copy.insn_type != InsnType::Move
            || !copy.payload.edge_copy
            || !matches!(copy.operands(), [SemanticExpression::Literal(_)])
            || !destinations.insert(copy.result.as_ref()?.code_var?)
        {
            return None;
        }
    }
    (!destinations.is_empty()).then_some(destinations)
}

fn same_suffix(left: &[SemanticNode], right: &[SemanticNode], region: RegionId) -> bool {
    let (
        Some((SemanticNode::Leave(left_exit), left)),
        Some((SemanticNode::Leave(right_exit), right)),
    ) = (left.split_last(), right.split_last())
    else {
        return false;
    };
    let same_exit = left_exit.target == region
        && right_exit.target == region
        && matches!(left_exit.kind, SemanticLeaveKind::Break)
        && matches!(right_exit.kind, SemanticLeaveKind::Break)
        && left_exit.condition.is_none()
        && right_exit.condition.is_none()
        && left_exit.cleanup.is_empty()
        && right_exit.cleanup.is_empty()
        && left_exit.edge.is_some()
        && left_exit.edge == right_exit.edge
        && left_exit.origin == right_exit.origin
        && left_exit.source == right_exit.source
        && left_exit.destination == right_exit.destination;
    same_exit
        && left.len() == right.len()
        && left.iter().zip(right).all(|(left, right)| {
            let (SemanticNode::BasicBlock(left), SemanticNode::BasicBlock(right)) = (left, right)
            else {
                return false;
            };
            left.id == right.id
                && left.statements.len() == right.statements.len()
                && left
                    .statements
                    .iter()
                    .zip(&right.statements)
                    .all(|(left, right)| {
                        left.origin == right.origin
                            && left.id() == right.id()
                            && left.result() == right.result()
                            && match (left.instruction_ref(), right.instruction_ref()) {
                                (Some(left), Some(right)) => same_operation(left, right),
                                (None, None) => left
                                    .value()
                                    .zip(right.value())
                                    .is_some_and(|(left, right)| same_expression(left, right)),
                                _ => false,
                            }
                    })
        })
}

fn same_operation(left: &SemanticOperation, right: &SemanticOperation) -> bool {
    left.id == right.id
        && left.offset == right.offset
        && left.result == right.result
        && left.operation_equivalent(right)
        && left.compound_target().is_none()
        && right.compound_target().is_none()
        && left.payload.lambda.is_none()
        && right.payload.lambda.is_none()
        && left.operands().len() == right.operands().len()
        && left
            .operands()
            .iter()
            .zip(right.operands())
            .all(|(left, right)| same_expression(left, right))
}

fn same_expression(left: &SemanticExpression, right: &SemanticExpression) -> bool {
    // Limit the proof to stable leaves and one operation over stable leaves.
    // More complex nested expressions keep their original case copies.
    match (left, right) {
        (SemanticExpression::Register(left), SemanticExpression::Register(right)) => left == right,
        (SemanticExpression::Literal(left), SemanticExpression::Literal(right)) => left == right,
        (SemanticExpression::Operation(left), SemanticExpression::Operation(right))
            if left
                .operands()
                .iter()
                .chain(right.operands())
                .all(|operand| {
                    matches!(
                        operand,
                        SemanticExpression::Register(_) | SemanticExpression::Literal(_)
                    )
                }) =>
        {
            same_operation(left, right)
        }
        _ => false,
    }
}
