//! Preserve comparisons that reuse an original value after its local changes.

use std::collections::{BTreeMap, BTreeSet};

use crate::ir::semantic::SemanticExpressionTransform;
use crate::ir::{
    ArgType, ArithOp, InsnArg, InsnNode, InsnType, InstructionId, RegisterArg, SemanticExpression,
    SemanticFoldError, SemanticFolder, SemanticInstructions, SemanticLabelKind, SemanticNode,
    SemanticOperation, SemanticStatement, SemanticVisitor, CFG,
};

use super::{
    phi::SsaCopyResolver, SourceInputs, SourceTypeEnvironment, SourceVariableError, SsaValueGraph,
    SsaVar,
};

pub(super) fn preserve(
    cfg: &CFG,
    values: &SsaValueGraph,
    root: &mut SemanticNode,
    next_variable: &mut u32,
    types: &mut SourceTypeEnvironment,
) -> Result<(), SourceVariableError> {
    let SemanticNode::Sequence(nodes) = root else {
        return Ok(());
    };
    let Some((entry @ SemanticNode::BasicBlock(entry_block), continuation)) = nodes.split_first()
    else {
        return Ok(());
    };
    let mut facts = UsesAndWrites::default();
    facts.visit_node(entry);
    let entry_writes = std::mem::take(&mut facts.writes);
    for node in continuation {
        facts.visit_node(node);
    }
    if facts.repeated.is_empty() || facts.has_other_control {
        return Ok(());
    }
    let inputs = SourceInputs::of(cfg);
    let resolver = SsaCopyResolver::new(cfg, values, &facts.definitions);
    let mut captures = Vec::new();
    for (value, register) in facts.repeated {
        let Some(variable) = register.code_var else {
            continue;
        };
        let entry_versions = entry_writes.get(&variable);
        let later_versions = facts.writes.get(&variable);
        if entry_versions.is_none() && later_versions.is_none() {
            continue;
        }
        let alias = resolver.resolve(InsnArg::Reg(register.clone()));
        let Some(source) = alias.as_register() else {
            continue;
        };
        let Some(source_value) = SsaVar::from_reg(source) else {
            continue;
        };
        if source.code_var != Some(variable) {
            continue;
        }
        let is_input = inputs.contains(&source_value);
        if !is_input && !facts.original_definitions.contains(&source_value) {
            continue;
        }
        // The unconditional entry block cannot clobber a value established
        // in the continuation. Its writes still matter for input values and
        // definitions in the entry block itself.
        let entry_versions =
            entry_versions.filter(|versions| is_input || versions.contains(&Some(source_value)));
        if !later_versions
            .into_iter()
            .chain(entry_versions)
            .flatten()
            .any(|version| *version != Some(value))
        {
            continue;
        }
        if facts.literal_definitions.contains(&source_value) {
            continue;
        }
        let Ok(ty) = types.register_type(&register).cloned() else {
            continue;
        };
        // An integer input can be captured before entering any handler's
        // protected range. A local defined within that range might not be
        // available on exceptional paths.
        if facts.has_catch && (!is_input || ty != ArgType::INT) {
            return Ok(());
        }
        // The saved local no longer has the original SSA annotation. A
        // distinct SSA type can still drive source casts and array rendering.
        if types
            .ssa_type(&register)
            .is_ok_and(|original| original != &ty)
        {
            return Ok(());
        }
        captures.push(Capture {
            value,
            source: source.clone(),
            after: (!is_input).then_some(source_value),
            ty,
        });
    }
    let mut comparisons_only = false;
    if captures.first().is_some_and(|first| {
        captures
            .iter()
            .any(|candidate| candidate.source.code_var != first.source.code_var)
    }) {
        // Two coalesced locals can have independent guard replays. This
        // recovery does not resolve any other competing versions within
        // either storage.
        if captures.len() != 2 || entry_block.id != cfg.entry {
            return Ok(());
        }
        let Some(SemanticNode::If { condition, .. }) = continuation.iter().find(|node| {
            !matches!(node, SemanticNode::Empty)
                && !matches!(node, SemanticNode::BasicBlock(block) if block.statements.is_empty())
        }) else {
            return Ok(());
        };
        let (crate::ir::SemanticPredicate::Test(test), _) = condition.value.without_negations()
        else {
            return Ok(());
        };
        captures.retain(|candidate| {
            candidate.after == Some(candidate.value)
                && candidate.ty == ArgType::INT
                && values
                    .value(candidate.value)
                    .and_then(|value| value.definition)
                    .filter(|position| position.block == cfg.entry)
                    .and_then(|position| cfg.block(position.block)?.insns.get(position.index))
                    .is_some_and(|operation| operation.insn_type == InsnType::Arith)
                && facts.replayed_tests.contains(&(test.id, candidate.value))
                && test
                    .operands()
                    .iter()
                    .filter_map(SemanticExpression::as_register)
                    .any(|read| SsaVar::from_reg(read) == Some(candidate.value))
                && entry_block
                    .statements
                    .iter()
                    .filter(|statement| {
                        statement
                            .origin
                            .as_ref()
                            .is_some_and(|origin| origin.block == cfg.entry)
                            && statement.result().is_some_and(|result| {
                                SsaVar::from_reg(result) == Some(candidate.value)
                                    && result.code_var == candidate.source.code_var
                            })
                    })
                    .count()
                    == 1
                && candidate
                    .source
                    .code_var
                    .is_some_and(|storage| facts.writes.contains_key(&storage))
                && facts
                    .writes
                    .values()
                    .all(|versions| !versions.contains(&Some(candidate.value)))
        });
        if captures.len() != 1 {
            return Ok(());
        }
        comparisons_only = true;
    }
    let mut at_entry = Vec::new();
    let mut replacements = SnapshotReads::default();
    for Capture {
        value,
        source,
        after,
        ty,
    } in captures
    {
        let id = *next_variable;
        *next_variable = id
            .checked_add(1)
            .ok_or(SourceVariableError::SyntheticIdentityExhausted)?;
        types.bind_variable(id, ty.clone())?;
        let mut saved = RegisterArg::new(source.reg_num, ty);
        saved.code_var = Some(id);
        let source_variable = source.code_var;
        let instruction = InsnNode::mov(saved.clone(), InsnArg::Reg(source));
        let assignment = SemanticStatement::instruction(instruction)?;
        if let Some(source_value) = after {
            replacements
                .after_definition
                .entry(source_value)
                .or_default()
                .push(assignment);
        } else {
            at_entry.push(assignment);
        }
        if comparisons_only {
            replacements.comparison_read = Some((value, source_variable, saved));
        } else {
            replacements.reads.insert(value, (source_variable, saved));
        }
    }
    if replacements.reads.is_empty() && replacements.comparison_read.is_none() {
        return Ok(());
    }
    *root = replacements.fold_node(std::mem::replace(root, SemanticNode::Empty))?;
    let prefix = match root {
        SemanticNode::Sequence(nodes) => nodes.as_mut_slice(),
        node => std::slice::from_mut(node),
    };
    if let SemanticNode::BasicBlock(block) = &mut prefix[0] {
        block.statements.splice(..0, at_entry);
    }
    Ok(())
}

struct Capture {
    value: SsaVar,
    source: RegisterArg,
    after: Option<SsaVar>,
    ty: ArgType,
}

#[derive(Default)]
struct UsesAndWrites {
    comparisons: foldhash::HashSet<(InstructionId, SsaVar)>,
    repeated: BTreeMap<SsaVar, RegisterArg>,
    replayed_tests: BTreeSet<(InstructionId, SsaVar)>,
    definitions: BTreeSet<SsaVar>,
    original_definitions: BTreeSet<SsaVar>,
    literal_definitions: BTreeSet<SsaVar>,
    writes: BTreeMap<u32, BTreeSet<Option<SsaVar>>>,
    has_catch: bool,
    has_other_control: bool,
}

impl SemanticVisitor for UsesAndWrites {
    fn enter_node(&mut self, node: &SemanticNode) {
        match node {
            SemanticNode::Empty
            | SemanticNode::BasicBlock(_)
            | SemanticNode::Sequence(_)
            | SemanticNode::If { .. }
            | SemanticNode::Leave(_) => {}
            SemanticNode::Try { finally: None, .. } => self.has_catch = true,
            SemanticNode::Label { label, body }
                if label.kind == SemanticLabelKind::Block
                    && matches!(body.as_ref(), SemanticNode::Try { finally: None, .. }) => {}
            _ => self.has_other_control = true,
        }
    }

    fn visit_operation(&mut self, operation: &SemanticOperation) {
        if operation.insn_type == InsnType::If && operation.id.is_valid() {
            let mut previous = None;
            for register in operation
                .operands()
                .iter()
                .filter_map(SemanticExpression::as_register)
            {
                if let Some(value) = SsaVar::from_reg(register) {
                    if previous != Some(value) && !self.comparisons.insert((operation.id, value)) {
                        self.replayed_tests.insert((operation.id, value));
                        self.repeated
                            .entry(value)
                            .or_insert_with(|| register.clone());
                    }
                    previous = Some(value);
                }
            }
        }
        crate::ir::semantic::walk_operation(self, operation);
    }

    fn visit_statement(&mut self, statement: &SemanticStatement) {
        if let Some(result) = statement.result() {
            if let Some(variable) = result.code_var {
                let value = SsaVar::from_reg(result);
                self.writes.entry(variable).or_default().insert(value);
                self.definitions.extend(value);
                if statement.origin.is_some() {
                    self.original_definitions.extend(value);
                }
                if statement.value().is_some_and(|value| value.literal_value().is_some())
                    || statement.instruction_ref().is_some_and(|operation| {
                        matches!(operation.insn_type, InsnType::Const | InsnType::Move)
                            && matches!(operation.operands(), [value] if value.literal_value().is_some())
                        || operation.insn_type == InsnType::Arith
                            && operation.payload.arith_op == Some(ArithOp::Mul)
                            && matches!(result.ty, ArgType::INT | ArgType::LONG)
                            && operation.operands().iter().any(|operand| operand.literal_value() == Some(0))
                    })
                {
                    self.literal_definitions.extend(value);
                }
            }
        }
        crate::ir::semantic::walk_statement(self, statement);
    }
}

#[derive(Default)]
struct SnapshotReads {
    reads: BTreeMap<SsaVar, (Option<u32>, RegisterArg)>,
    comparison_read: Option<(SsaVar, Option<u32>, RegisterArg)>,
    after_definition: BTreeMap<SsaVar, Vec<SemanticStatement>>,
}

impl SemanticExpressionTransform for SnapshotReads {
    fn transform_operation(&mut self, mut operation: SemanticOperation) -> SemanticExpression {
        if let Some((value, storage, saved)) = &self.comparison_read {
            if operation.id.is_valid() && operation.insn_type == InsnType::If {
                // All comparisons of this SSA value share the saved read.
                // A compound guard can replay several original comparisons.
                let is_saved_read = |read: &RegisterArg| {
                    read.code_var == *storage && SsaVar::from_reg(read) == Some(*value)
                };
                for operand in operation.operands_mut() {
                    match operand {
                        SemanticExpression::Register(read) if is_saved_read(read) => {
                            *read = saved.clone();
                        }
                        SemanticExpression::Operation(multiply)
                            if multiply.id.is_valid()
                                && multiply.insn_type == InsnType::Arith
                                && multiply.payload.arith_op == Some(ArithOp::Mul)
                                && multiply.compound_target().is_none()
                                && multiply
                                    .result
                                    .as_ref()
                                    .is_some_and(|result| result.ty == ArgType::INT) =>
                        {
                            if let [SemanticExpression::Register(read), SemanticExpression::Literal(factor)] =
                                multiply.operands_mut()
                            {
                                if factor.ty == ArgType::INT && is_saved_read(read) {
                                    *read = saved.clone();
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        SemanticExpression::Operation(operation)
    }

    fn transform_register(&mut self, register: RegisterArg) -> SemanticExpression {
        let register = SsaVar::from_reg(&register)
            .and_then(|value| self.reads.get(&value))
            .filter(|(source, _)| *source == register.code_var)
            .map(|(_, saved)| saved.clone())
            .unwrap_or(register);
        SemanticExpression::Register(register)
    }
}

impl SemanticFolder for SnapshotReads {
    type Error = SemanticFoldError;

    fn finish_node(&mut self, mut node: SemanticNode) -> Result<SemanticNode, Self::Error> {
        SemanticInstructions::transform_node(&mut node, self)?;
        if let SemanticNode::BasicBlock(block) = &mut node {
            if !self.after_definition.is_empty() {
                let mut statements = Vec::with_capacity(block.statements.len());
                for statement in std::mem::take(&mut block.statements) {
                    let origin = statement.origin.is_some();
                    let value = statement.result().and_then(SsaVar::from_reg);
                    statements.push(statement);
                    if origin {
                        if let Some(initializers) =
                            value.and_then(|value| self.after_definition.get(&value))
                        {
                            statements.extend(initializers.iter().cloned());
                        }
                    }
                }
                block.statements = statements;
            }
        }
        Ok(node)
    }
}
