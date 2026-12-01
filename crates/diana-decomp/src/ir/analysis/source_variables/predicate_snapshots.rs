//! Preserve comparisons that reuse an original value after its local changes.

use std::collections::{BTreeMap, BTreeSet};

use crate::ir::semantic::SemanticExpressionTransform;
use crate::ir::{
    ArgType, ArithOp, InsnArg, InsnNode, InsnType, InstructionId, RegisterArg, SemanticExpression,
    SemanticFoldError, SemanticFolder, SemanticInstructions, SemanticNode, SemanticOperation,
    SemanticStatement, SemanticVisitor, CFG,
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
    if !matches!(nodes.first(), Some(SemanticNode::BasicBlock(_))) {
        return Ok(());
    }
    let mut facts = UsesAndWrites::default();
    facts.visit_node(root);
    if facts.repeated.is_empty() || facts.has_other_control {
        return Ok(());
    }
    let inputs = SourceInputs::of(cfg);
    let resolver = SsaCopyResolver::new(cfg, values, &facts.definitions);
    let mut captures = Vec::new();
    let mut storage = None;
    for (value, register) in facts.repeated {
        let Some(variable) = register.code_var else {
            continue;
        };
        if !facts
            .writes
            .get(&variable)
            .is_some_and(|versions| versions.iter().any(|version| *version != Some(value)))
        {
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
        if facts.literal_definitions.contains(&source_value) {
            continue;
        }
        let Ok(ty) = types.register_type(&register).cloned() else {
            continue;
        };
        // The saved local no longer has the original SSA annotation. A
        // distinct SSA type can still drive source casts and array rendering.
        if types
            .ssa_type(&register)
            .is_ok_and(|original| original != &ty)
        {
            return Ok(());
        }
        // Stay within one source variable's assignments. With several
        // coalesced variables, a replay can also affect another variable's
        // recovered definition or selection of a merge input.
        if storage.is_some_and(|other| variable != other) {
            return Ok(());
        }
        storage = Some(variable);
        captures.push(Capture {
            value,
            source: source.clone(),
            after: (!is_input).then_some(source_value),
            ty,
        });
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
        replacements.reads.insert(value, (source_variable, saved));
    }
    if replacements.reads.is_empty() {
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
    definitions: BTreeSet<SsaVar>,
    original_definitions: BTreeSet<SsaVar>,
    literal_definitions: BTreeSet<SsaVar>,
    writes: BTreeMap<u32, BTreeSet<Option<SsaVar>>>,
    has_other_control: bool,
}

impl SemanticVisitor for UsesAndWrites {
    fn enter_node(&mut self, node: &SemanticNode) {
        self.has_other_control |= !matches!(
            node,
            SemanticNode::Empty
                | SemanticNode::BasicBlock(_)
                | SemanticNode::Sequence(_)
                | SemanticNode::If { .. }
                | SemanticNode::Leave(_)
        );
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
    after_definition: BTreeMap<SsaVar, Vec<SemanticStatement>>,
}

impl SemanticExpressionTransform for SnapshotReads {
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
