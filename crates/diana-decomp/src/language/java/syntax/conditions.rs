//! Path-sensitive predicate reduction for Java control syntax.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::ir::bdd::{Bdd, BddContext};
use crate::ir::semantic::{
    CompletionDomain, CompletionInterpreter, SemanticExpressionTransform, SemanticTransfer,
};
use crate::ir::{
    analysis::{SourceTypeEnvironment, SsaVar},
    ArgType, BoolExpr, BoolVariable, IfOp, InsnType, InstructionId, PrimitiveType, SemanticCatch,
    SemanticExpression, SemanticFinally, SemanticFoldError, SemanticInstructions, SemanticLabel,
    SemanticLeave, SemanticLeaveKind, SemanticLoopControl, SemanticLoopKind, SemanticNode,
    SemanticOperation, SemanticPredicate, SemanticStatementKind, SemanticSwitchCase,
    SemanticVisitor,
};

pub(super) struct PathConditionSyntax;

impl PathConditionSyntax {
    pub(super) fn apply(
        &self,
        root: &mut SemanticNode,
        types: &SourceTypeEnvironment,
    ) -> Result<bool, SemanticFoldError> {
        let catalog = PredicateCatalog::collect(root);
        let domain = PathConditionDomain::new(catalog, types);
        let mut reduction = PathConditionReduction::new(domain, types);
        match reduction.apply(root) {
            Ok(reduced) => {
                *root = reduced;
                Ok(reduction.changed)
            }
            Err(SemanticFoldError::BooleanDomain(source)) if source.is_resource_limit() => {
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }
}

struct PredicateCatalog {
    tests: BTreeMap<InstructionId, crate::ir::SemanticOperation>,
    repeated: BTreeSet<InstructionId>,
    literal_tests: BTreeMap<InstructionId, bool>,
    assignment_variables: BTreeSet<u32>,
    consistent_tests: bool,
    lexical_selections: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum ComparisonValue {
    Ssa(SsaVar),
    Literal(i64, ArgType),
}

impl ComparisonValue {
    fn analyze(mut value: &SemanticExpression) -> Option<Self> {
        while let SemanticExpression::Operation(operation) = value {
            if !matches!(operation.insn_type, InsnType::Const | InsnType::Move)
                || operation.operands().len() != 1
            {
                break;
            }
            value = &operation.operands()[0];
        }
        match value {
            SemanticExpression::Register(register) => SsaVar::from_reg(register).map(Self::Ssa),
            SemanticExpression::Literal(literal) => {
                Some(Self::Literal(literal.value, literal.ty.clone()))
            }
            SemanticExpression::Operation(_) | SemanticExpression::Select { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum ComparisonRelation {
    Equal,
    LessThan,
    LessThanOrEqual,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ComparisonAtom {
    relation: ComparisonRelation,
    left: ComparisonValue,
    right: ComparisonValue,
}

struct ComparisonTest {
    atom: ComparisonAtom,
    polarity: bool,
}

impl ComparisonTest {
    fn analyze(test: &SemanticOperation, types: &SourceTypeEnvironment) -> Option<Self> {
        (test.insn_type == InsnType::If).then_some(())?;
        let [left, right] = test.operands() else {
            return None;
        };
        if !left.effects().is_pure() || !right.effects().is_pure() {
            return None;
        }
        let ordered = [left, right].into_iter().all(|value| {
            value
                .as_register()
                .and_then(|register| types.register_type(register).ok())
                .or_else(|| value.declared_type())
                .and_then(ArgType::as_primitive)
                .is_some_and(PrimitiveType::is_integral)
        });
        let left = ComparisonValue::analyze(left)?;
        let right = ComparisonValue::analyze(right)?;
        let (relation, left, right, polarity) = match test.payload.if_op? {
            IfOp::Eq | IfOp::Ne => {
                let (left, right) = if left <= right {
                    (left, right)
                } else {
                    (right, left)
                };
                (
                    ComparisonRelation::Equal,
                    left,
                    right,
                    test.payload.if_op == Some(IfOp::Eq),
                )
            }
            IfOp::Lt => (ComparisonRelation::LessThan, left, right, true),
            IfOp::Ge if ordered => (ComparisonRelation::LessThan, left, right, false),
            IfOp::Ge => (ComparisonRelation::LessThanOrEqual, right, left, true),
            IfOp::Gt => (ComparisonRelation::LessThan, right, left, true),
            IfOp::Le if ordered => (ComparisonRelation::LessThan, right, left, false),
            IfOp::Le => (ComparisonRelation::LessThanOrEqual, left, right, true),
        };
        Some(Self {
            atom: ComparisonAtom {
                relation,
                left,
                right,
            },
            polarity,
        })
    }
}

#[derive(Clone, Copy)]
struct PredicateAlias {
    representative: InstructionId,
    negated: bool,
}

#[derive(Default)]
struct PredicateAliases {
    by_instruction: BTreeMap<InstructionId, PredicateAlias>,
}

impl PredicateAliases {
    fn analyze(
        tests: &BTreeMap<InstructionId, SemanticOperation>,
        types: &SourceTypeEnvironment,
    ) -> Self {
        if tests.len() < 2 {
            return Self::default();
        }
        let mut representatives = BTreeMap::<ComparisonAtom, (InstructionId, bool)>::new();
        let mut aliases = Self::default();
        for (&instruction, operation) in tests {
            let Some(test) = ComparisonTest::analyze(operation, types) else {
                continue;
            };
            let (representative, polarity) = *representatives
                .entry(test.atom)
                .or_insert((instruction, test.polarity));
            if representative == instruction {
                continue;
            }
            aliases.by_instruction.insert(
                instruction,
                PredicateAlias {
                    representative,
                    negated: polarity != test.polarity,
                },
            );
        }
        aliases
    }

    fn symbol(&self, symbol: BoolVariable) -> BoolVariable {
        match symbol {
            BoolVariable::Instruction(instruction) => self
                .by_instruction
                .get(&instruction)
                .map(|alias| BoolVariable::Instruction(alias.representative))
                .unwrap_or(symbol),
            _ => symbol,
        }
    }

    fn instruction(&self, id: InstructionId) -> BoolExpr {
        let Some(alias) = self.by_instruction.get(&id) else {
            return BoolExpr::instruction(id);
        };
        let symbol = BoolExpr::instruction(alias.representative);
        if alias.negated {
            BoolExpr::not(symbol)
        } else {
            symbol
        }
    }

    fn rewrite(&self, expression: BoolExpr) -> BoolExpr {
        let mut tasks = vec![PredicateAliasTask::Visit(expression)];
        let mut results = Vec::new();
        while let Some(task) = tasks.pop() {
            match task {
                PredicateAliasTask::Visit(BoolExpr::Symbol(BoolVariable::Instruction(
                    instruction,
                ))) => {
                    results.push(self.instruction(instruction));
                }
                PredicateAliasTask::Visit(BoolExpr::Symbol(symbol)) => {
                    results.push(BoolExpr::Symbol(symbol));
                }
                PredicateAliasTask::Visit(BoolExpr::True) => results.push(BoolExpr::True),
                PredicateAliasTask::Visit(BoolExpr::False) => results.push(BoolExpr::False),
                PredicateAliasTask::Visit(BoolExpr::Not(inner)) => {
                    tasks.push(PredicateAliasTask::Not);
                    tasks.push(PredicateAliasTask::Visit(*inner));
                }
                PredicateAliasTask::Visit(BoolExpr::And(terms)) => {
                    tasks.push(PredicateAliasTask::Junction {
                        count: terms.len(),
                        conjunction: true,
                    });
                    tasks.extend(terms.into_iter().rev().map(PredicateAliasTask::Visit));
                }
                PredicateAliasTask::Visit(BoolExpr::Or(terms)) => {
                    tasks.push(PredicateAliasTask::Junction {
                        count: terms.len(),
                        conjunction: false,
                    });
                    tasks.extend(terms.into_iter().rev().map(PredicateAliasTask::Visit));
                }
                PredicateAliasTask::Not => {
                    let operand = results.pop().expect("predicate alias operand");
                    results.push(BoolExpr::not(operand));
                }
                PredicateAliasTask::Junction { count, conjunction } => {
                    let start = results
                        .len()
                        .checked_sub(count)
                        .expect("predicate alias arity");
                    let terms = results.drain(start..).collect();
                    results.push(if conjunction {
                        BoolExpr::and(terms)
                    } else {
                        BoolExpr::or(terms)
                    });
                }
            }
        }
        debug_assert_eq!(results.len(), 1);
        results.pop().unwrap_or(BoolExpr::False)
    }
}

enum PredicateAliasTask {
    Visit(BoolExpr),
    Not,
    Junction { count: usize, conjunction: bool },
}

impl PredicateCatalog {
    fn collect(root: &SemanticNode) -> Self {
        let mut catalog = Self {
            tests: BTreeMap::new(),
            repeated: BTreeSet::new(),
            literal_tests: BTreeMap::new(),
            assignment_variables: BTreeSet::new(),
            consistent_tests: true,
            lexical_selections: true,
        };
        catalog.visit_node(root);
        catalog
    }

    fn record(&mut self, predicate: &SemanticPredicate) {
        let mut pending = smallvec::SmallVec::<[&SemanticPredicate; 4]>::new();
        let mut current = predicate;
        loop {
            match current {
                SemanticPredicate::Test(test) => {
                    let literal = self
                        .lexical_selections
                        .then(|| Self::literal_comparison(test))
                        .flatten();
                    if let Some(previous) = self.tests.insert(test.id, test.clone()) {
                        self.repeated.insert(test.id);
                        self.consistent_tests &= Self::same_comparison(&previous, test);
                        self.lexical_selections &= self.consistent_tests;
                        if self.literal_tests.get(&test.id).copied() != literal {
                            self.literal_tests.remove(&test.id);
                        }
                    } else if let Some(literal) = literal {
                        self.literal_tests.insert(test.id, literal);
                    }
                }
                SemanticPredicate::Not(inner) => {
                    current = inner;
                    continue;
                }
                SemanticPredicate::And(terms) | SemanticPredicate::Or(terms) => {
                    pending.extend(terms)
                }
                SemanticPredicate::True | SemanticPredicate::False => {}
            }
            let Some(next) = pending.pop() else { break };
            current = next;
        }
    }

    fn literal_comparison(test: &SemanticOperation) -> Option<bool> {
        (test.id.is_valid()
            && test
                .operands()
                .iter()
                .all(|operand| operand.literal_value().is_some())
            && test.effects().without_control().is_pure())
        .then(|| SemanticPredicate::constant_test(test))?
    }

    fn same_comparison(left: &SemanticOperation, right: &SemanticOperation) -> bool {
        left.id.is_valid()
            && left.operation_equivalent(right)
            && left.effects().without_control().is_pure()
            && right.effects().without_control().is_pure()
            && left.compound_target().is_none()
            && right.compound_target().is_none()
            && left.operands().len() == right.operands().len()
            && left
                .operands()
                .iter()
                .zip(right.operands())
                .all(|(left, right)| Self::same_comparison_operand(left, right))
    }

    fn same_comparison_operand(left: &SemanticExpression, right: &SemanticExpression) -> bool {
        if Self::same_leaf(left, right) {
            return true;
        }
        let (Some(left), Some(right)) = (left.as_operation(), right.as_operation()) else {
            return false;
        };
        // Comparisons can carry an inlined arithmetic operation. Its original
        // identity, operation and scalar operands must all agree.
        left.id == right.id
            && left.result == right.result
            && left.operation_equivalent(right)
            && left.compound_target().is_none()
            && right.compound_target().is_none()
            && left.operands().len() == right.operands().len()
            && left
                .operands()
                .iter()
                .zip(right.operands())
                .all(|(left, right)| Self::same_leaf(left, right))
    }

    fn same_leaf(left: &SemanticExpression, right: &SemanticExpression) -> bool {
        match (left.as_register(), right.as_register()) {
            (Some(left), Some(right)) => left == right,
            _ => ComparisonValue::analyze(left)
                .zip(ComparisonValue::analyze(right))
                .is_some_and(|(left, right)| left == right),
        }
    }
}

impl SemanticVisitor for PredicateCatalog {
    fn enter_node(&mut self, node: &SemanticNode) {
        self.lexical_selections &= match node {
            SemanticNode::Empty
            | SemanticNode::Sequence(_)
            | SemanticNode::BasicBlock(_)
            | SemanticNode::If { .. } => true,
            SemanticNode::Leave(leave) => {
                leave.condition.is_none()
                    && leave.cleanup.is_empty()
                    && matches!(
                        leave.kind,
                        SemanticLeaveKind::Return(_) | SemanticLeaveKind::Throw(_)
                    )
            }
            _ => false,
        };
    }

    fn visit_statement(&mut self, statement: &crate::ir::SemanticStatement) {
        if let Some(assignment) = BooleanAssignment::analyze(statement) {
            self.assignment_variables.insert(assignment.variable);
        }
        crate::ir::semantic::walk_statement(self, statement);
    }

    fn visit_operation(&mut self, operation: &SemanticOperation) {
        if operation.contains_select() {
            crate::ir::semantic::walk_operation(self, operation);
        }
    }
    fn visit_predicate(&mut self, predicate: &SemanticPredicate) {
        self.record(predicate);
    }
}

struct PathConditionDomain {
    bdd: BddContext,
    tests: BTreeMap<InstructionId, crate::ir::SemanticOperation>,
    aliases: PredicateAliases,
    volatile_tests: BTreeSet<InstructionId>,
    literal_tests: BTreeMap<InstructionId, bool>,
    literal_care: OnceCell<Option<Bdd>>,
    boolean_tests: BTreeMap<InstructionId, BooleanTest>,
    has_assignments: bool,
    consistent_tests: bool,
    lexical_selections: bool,
}

impl PathConditionDomain {
    fn new(catalog: PredicateCatalog, types: &SourceTypeEnvironment) -> Self {
        let aliases = PredicateAliases::analyze(&catalog.tests, types);
        let symbols = catalog
            .tests
            .keys()
            .map(|id| aliases.symbol(BoolVariable::Instruction(*id)))
            .collect::<BTreeSet<_>>();
        let volatile_tests = catalog
            .repeated
            .into_iter()
            .filter(|id| {
                catalog.tests.get(id).is_some_and(|test| {
                    test.operands()
                        .iter()
                        .any(|operand| !operand.effects().is_pure())
                        || test
                            .compound_target()
                            .is_some_and(|target| !target.effects().is_pure())
                })
            })
            .collect();
        let mut boolean_tests = BTreeMap::new();
        let has_assignments = !catalog.assignment_variables.is_empty();
        if has_assignments {
            for (&instruction, test) in &catalog.tests {
                let Some(test) = BooleanTest::analyze(test, types) else {
                    continue;
                };
                if catalog.assignment_variables.contains(&test.variable) {
                    boolean_tests.insert(instruction, test);
                }
            }
        }
        Self {
            bdd: BddContext::new(&symbols),
            tests: catalog.tests,
            aliases,
            volatile_tests,
            literal_tests: catalog.literal_tests,
            literal_care: OnceCell::new(),
            boolean_tests,
            has_assignments,
            consistent_tests: catalog.consistent_tests,
            lexical_selections: catalog.lexical_selections,
        }
    }

    fn truth(&self) -> Bdd {
        self.bdd.truth()
    }

    fn selection_care(&self, care: Bdd) -> Option<Bdd> {
        let literals = self
            .literal_care
            .get_or_init(|| {
                self.literal_tests.iter().try_fold(
                    self.truth(),
                    |known, (&instruction, &expected)| {
                        let test = self.aliases.instruction(instruction);
                        let test = if expected { test } else { BoolExpr::not(test) };
                        let literal = self.bdd.compile(&test).ok()?;
                        self.bdd.and(known, literal).ok()
                    },
                )
            })
            .as_ref()?;
        self.bdd.and(care, *literals).ok()
    }

    fn simplify(&self, predicate: SemanticPredicate, care: Bdd) -> PredicateFact {
        if self.is_volatile(&predicate) {
            return PredicateFact::unchanged(predicate);
        }
        let Some(expression) = self.predicate_expression(&predicate).ok() else {
            return PredicateFact::unchanged(predicate);
        };
        let Some(value) = self.bdd.compile(&expression).ok() else {
            return PredicateFact::unchanged(predicate);
        };
        let Some(constrained) = self.bdd.constrain(value, care).ok() else {
            return PredicateFact::known(predicate, value);
        };
        // A path can determine the answer without eliminating the work.
        // In particular, the left side of "call() || knownTrue" still
        // runs and can throw. Keep that occurrence in evaluation order.
        // The predicate can already be a contradiction in the BDD
        // before applying path facts, even with several tests between
        // the two mutually exclusive comparisons.
        let constant_chain = self.consistent_tests
            && (value.is_true() || value.is_false())
            && matches!(
                predicate.without_negations().0,
                SemanticPredicate::And(_) | SemanticPredicate::Or(_)
            );
        if (constrained == value && !constant_chain) || !predicate.effects().is_pure() {
            return PredicateFact::known(predicate, value);
        }
        let Some((expression, nodes)) = self.bdd.expression(constrained, 1_024).ok().flatten()
        else {
            return PredicateFact::known(predicate, value);
        };
        if nodes > Self::size(&predicate) {
            return PredicateFact::known(predicate, value);
        }
        let Some(replacement) = self.lower(expression) else {
            return PredicateFact::known(predicate, value);
        };
        if !replacement.effects().is_pure() {
            return PredicateFact::known(predicate, value);
        }
        PredicateFact {
            predicate: replacement,
            value: Some(value),
            changed: true,
        }
    }

    fn is_volatile(&self, predicate: &SemanticPredicate) -> bool {
        if self.volatile_tests.is_empty() {
            return false;
        }
        if let (SemanticPredicate::Test(test), _) = predicate.without_negations() {
            return self.volatile_tests.contains(&test.id);
        }
        predicate.symbols().iter().any(|symbol| {
            matches!(
                symbol,
                BoolVariable::Instruction(instruction)
                    if self.volatile_tests.contains(instruction)
            )
        })
    }

    fn assume(&self, care: Bdd, value: Option<Bdd>, expected: bool) -> Bdd {
        let Some(value) = value else {
            return care;
        };
        let value = if expected {
            Ok(value)
        } else {
            self.bdd.not(value)
        };
        value
            .and_then(|value| self.bdd.and(care, value))
            .unwrap_or(care)
    }

    fn complements(
        &self,
        left: &SemanticPredicate,
        right: &SemanticPredicate,
    ) -> Result<bool, SemanticFoldError> {
        if !left.effects().is_pure()
            || !right.effects().is_pure()
            || self.is_volatile(left)
            || self.is_volatile(right)
        {
            return Ok(false);
        }
        let left = self.bdd.compile(&self.predicate_expression(left)?)?;
        let right = self.bdd.compile(&self.predicate_expression(right)?)?;
        Ok(self.bdd.not(left)? == right)
    }

    fn predicate_expression(
        &self,
        predicate: &SemanticPredicate,
    ) -> Result<BoolExpr, SemanticFoldError> {
        if self.aliases.by_instruction.is_empty() {
            return predicate.domain();
        }
        let (base, negated) = predicate.without_negations();
        if let SemanticPredicate::Test(test) = base {
            let symbol = self.aliases.instruction(test.id);
            return Ok(if negated {
                BoolExpr::not(symbol)
            } else {
                symbol
            });
        }
        Ok(self.aliases.rewrite(predicate.domain()?))
    }

    fn assume_variables(
        &self,
        known: &BooleanState,
        predicate: &SemanticPredicate,
        expected: bool,
    ) -> BooleanState {
        let mut result = known.clone();
        self.assume_predicate(&mut result, predicate, expected);
        result
    }

    fn assume_predicate(
        &self,
        known: &mut BooleanState,
        predicate: &SemanticPredicate,
        expected: bool,
    ) {
        if self.boolean_tests.is_empty() {
            return;
        }
        match predicate {
            SemanticPredicate::Test(test) => {
                let Some(test) = self.boolean_tests.get(&test.id) else {
                    return;
                };
                known
                    .values
                    .insert(test.variable, expected == test.predicate_matches_source);
            }
            SemanticPredicate::Not(inner) => self.assume_predicate(known, inner, !expected),
            SemanticPredicate::And(terms) if expected => {
                for term in terms {
                    self.assume_predicate(known, term, true);
                }
            }
            SemanticPredicate::Or(terms) if !expected => {
                for term in terms {
                    self.assume_predicate(known, term, false);
                }
            }
            SemanticPredicate::True
            | SemanticPredicate::False
            | SemanticPredicate::And(_)
            | SemanticPredicate::Or(_) => {}
        }
    }

    fn invalidate_after(&self, known: &mut BooleanState, node: &SemanticNode) {
        if !known.values.is_empty() {
            BooleanWrites(known).visit_node(node);
        }
    }

    fn invalidate_after_statement(
        &self,
        known: &mut BooleanState,
        statement: &crate::ir::SemanticStatement,
    ) {
        known.invalidate(statement.result().and_then(|result| result.code_var));
    }

    fn after_child(
        &self,
        node: &SemanticNode,
        care: Bdd,
        mut known: BooleanState,
    ) -> Result<(Bdd, BooleanState), SemanticFoldError> {
        // Incoming boolean values are read only when retaining or removing
        // a literal assignment in this method.
        if !self.has_assignments {
            let completion = CompletionInterpreter::analyze(node, self)?;
            return Ok((self.bdd.and(care, completion.normal)?, known));
        }
        if let SemanticNode::If {
            condition,
            then_node,
            else_node,
        } = node
        {
            // Both the next care condition and the boolean facts use the
            // original arms' completions, before this child is rewritten.
            let then_state = CompletionInterpreter::analyze(then_node, self)?;
            let else_state = else_node
                .as_deref()
                .map(|node| CompletionInterpreter::analyze(node, self))
                .transpose()?;
            let then_abrupt = then_state.normal.is_false();
            let else_abrupt = else_state
                .as_ref()
                .is_some_and(|state| state.normal.is_false());
            let completion = self.branch(condition, then_state, else_state)?;
            let next_care = self.bdd.and(care, completion.normal)?;
            if then_abrupt != else_abrupt {
                let follows_true = else_abrupt;
                self.assume_predicate(&mut known, condition, follows_true);
                if let Some(completing) = if follows_true {
                    Some(then_node.as_ref())
                } else {
                    else_node.as_deref()
                } {
                    self.invalidate_after(&mut known, completing);
                }
            } else {
                self.invalidate_after(&mut known, node);
            }
            return Ok((next_care, known));
        }
        let completion = CompletionInterpreter::analyze(node, self)?;
        let next_care = self.bdd.and(care, completion.normal)?;
        if let SemanticNode::BasicBlock(block) = node {
            for statement in &block.statements {
                if let Some(assignment) = BooleanAssignment::analyze(statement) {
                    known.values.insert(assignment.variable, assignment.value);
                } else {
                    self.invalidate_after_statement(&mut known, statement);
                }
            }
        } else {
            self.invalidate_after(&mut known, node);
        }
        Ok((next_care, known))
    }

    fn lower(&self, expression: BoolExpr) -> Option<SemanticPredicate> {
        let mut tasks = vec![PredicateTask::Visit(expression)];
        let mut results = Vec::new();
        while let Some(task) = tasks.pop() {
            match task {
                PredicateTask::Visit(expression) => match expression {
                    BoolExpr::True => results.push(SemanticPredicate::True),
                    BoolExpr::False => results.push(SemanticPredicate::False),
                    BoolExpr::Symbol(BoolVariable::Instruction(instruction)) => results.push(
                        SemanticPredicate::Test(self.tests.get(&instruction)?.clone()),
                    ),
                    BoolExpr::Symbol(_) => return None,
                    BoolExpr::Not(inner) => {
                        tasks.push(PredicateTask::Not);
                        tasks.push(PredicateTask::Visit(*inner));
                    }
                    BoolExpr::And(terms) => {
                        let count = terms.len();
                        tasks.push(PredicateTask::Junction {
                            count,
                            conjunction: true,
                        });
                        tasks.extend(terms.into_iter().rev().map(PredicateTask::Visit));
                    }
                    BoolExpr::Or(terms) => {
                        let count = terms.len();
                        tasks.push(PredicateTask::Junction {
                            count,
                            conjunction: false,
                        });
                        tasks.extend(terms.into_iter().rev().map(PredicateTask::Visit));
                    }
                },
                PredicateTask::Not => {
                    let inner = results.pop()?;
                    results.push(inner.negate());
                }
                PredicateTask::Junction { count, conjunction } => {
                    let start = results.len().checked_sub(count)?;
                    let terms = results.drain(start..).collect();
                    results.push(if conjunction {
                        SemanticPredicate::And(terms)
                    } else {
                        SemanticPredicate::Or(terms)
                    });
                }
            }
        }
        (results.len() == 1).then(|| results.pop()).flatten()
    }

    fn size(predicate: &SemanticPredicate) -> usize {
        let mut size = 0usize;
        let mut pending = vec![predicate];
        while let Some(predicate) = pending.pop() {
            size = size.saturating_add(1);
            match predicate {
                SemanticPredicate::Not(inner) => pending.push(inner),
                SemanticPredicate::And(terms) | SemanticPredicate::Or(terms) => {
                    pending.extend(terms)
                }
                SemanticPredicate::True | SemanticPredicate::False | SemanticPredicate::Test(_) => {
                }
            }
        }
        size
    }
}

#[derive(Clone, Default)]
struct BooleanState {
    values: BTreeMap<u32, bool>,
}

impl BooleanState {
    fn invalidate(&mut self, variable: Option<u32>) {
        if let Some(variable) = variable {
            self.values.remove(&variable);
        }
    }

    fn proves(&self, variable: u32, value: bool) -> bool {
        self.values.get(&variable) == Some(&value)
    }
}

struct BooleanWrites<'a>(&'a mut BooleanState);

impl SemanticVisitor for BooleanWrites<'_> {
    fn visit_statement(&mut self, statement: &crate::ir::SemanticStatement) {
        self.0
            .invalidate(statement.result().and_then(|result| result.code_var));
    }

    fn visit_predicate(&mut self, _: &SemanticPredicate) {}
    fn visit_expression(&mut self, _: &SemanticExpression) {}
}

#[derive(Clone, Copy)]
struct BooleanTest {
    variable: u32,
    predicate_matches_source: bool,
}

impl BooleanTest {
    fn analyze(test: &SemanticOperation, types: &SourceTypeEnvironment) -> Option<Self> {
        (test.insn_type == InsnType::If).then_some(())?;
        let predicate_matches_source = match test.payload.if_op? {
            IfOp::Ne => true,
            IfOp::Eq => false,
            IfOp::Lt | IfOp::Ge | IfOp::Gt | IfOp::Le => return None,
        };
        let [left, right] = test.operands() else {
            return None;
        };
        let register = if Self::boolean_literal(right) == Some(false) {
            Self::direct_register(left)?
        } else if Self::boolean_literal(left) == Some(false) {
            Self::direct_register(right)?
        } else {
            return None;
        };
        (types.register_type(register).ok() == Some(&ArgType::BOOLEAN)).then_some(Self {
            variable: register.code_var?,
            predicate_matches_source,
        })
    }

    fn direct_register(value: &SemanticExpression) -> Option<&crate::ir::RegisterArg> {
        match Self::canonical(value) {
            SemanticExpression::Register(register) => Some(register),
            SemanticExpression::Literal(_)
            | SemanticExpression::Operation(_)
            | SemanticExpression::Select { .. } => None,
        }
    }

    fn boolean_literal(value: &SemanticExpression) -> Option<bool> {
        match Self::canonical(value) {
            SemanticExpression::Literal(literal) => match literal.value {
                0 => Some(false),
                1 => Some(true),
                _ => None,
            },
            SemanticExpression::Register(_)
            | SemanticExpression::Operation(_)
            | SemanticExpression::Select { .. } => None,
        }
    }

    fn canonical(mut value: &SemanticExpression) -> &SemanticExpression {
        while let SemanticExpression::Operation(operation) = value {
            if !matches!(operation.insn_type, InsnType::Const | InsnType::Move)
                || operation.operands().len() != 1
            {
                break;
            }
            value = &operation.operands()[0];
        }
        value
    }
}

struct BooleanAssignment {
    variable: u32,
    value: bool,
}

impl BooleanAssignment {
    fn analyze(statement: &crate::ir::SemanticStatement) -> Option<Self> {
        let result = statement.result()?;
        let value = match &statement.kind {
            SemanticStatementKind::Definition { value, .. } => BooleanTest::boolean_literal(value)?,
            SemanticStatementKind::Instruction(operation) => {
                if !matches!(operation.insn_type, InsnType::Const | InsnType::Move)
                    || operation.operands().len() != 1
                {
                    return None;
                }
                BooleanTest::boolean_literal(&operation.operands()[0])?
            }
        };
        Some(Self {
            variable: result.code_var?,
            value,
        })
    }
}

#[derive(Clone)]
struct PathCompletion {
    normal: Bdd,
    abrupt: BTreeMap<SemanticTransfer, Bdd>,
}

impl PathCompletion {
    fn normal(domain: &PathConditionDomain) -> Self {
        Self {
            normal: domain.bdd.truth(),
            abrupt: BTreeMap::new(),
        }
    }

    fn abrupt(domain: &PathConditionDomain, transfer: SemanticTransfer) -> Self {
        Self {
            normal: domain.bdd.falsity(),
            abrupt: BTreeMap::from([(transfer, domain.bdd.truth())]),
        }
    }

    fn gate(
        mut self,
        domain: &PathConditionDomain,
        condition: Bdd,
    ) -> Result<Self, SemanticFoldError> {
        self.normal = domain.bdd.and(condition, self.normal)?;
        for value in self.abrupt.values_mut() {
            *value = domain.bdd.and(condition, *value)?;
        }
        self.abrupt.retain(|_, value| !value.is_false());
        Ok(self)
    }

    fn merge_abrupt(
        domain: &PathConditionDomain,
        target: &mut BTreeMap<SemanticTransfer, Bdd>,
        source: BTreeMap<SemanticTransfer, Bdd>,
    ) -> Result<(), SemanticFoldError> {
        for (transfer, condition) in source {
            let merged = match target.get(&transfer).copied() {
                Some(current) => domain.bdd.or(current, condition)?,
                None => condition,
            };
            target.insert(transfer, merged);
        }
        Ok(())
    }

    fn alternatives(
        domain: &PathConditionDomain,
        children: impl IntoIterator<Item = Self>,
    ) -> Result<Self, SemanticFoldError> {
        let mut result = Self {
            normal: domain.bdd.falsity(),
            abrupt: BTreeMap::new(),
        };
        for child in children {
            result.normal = domain.bdd.or(result.normal, child.normal)?;
            Self::merge_abrupt(domain, &mut result.abrupt, child.abrupt)?;
        }
        Ok(result)
    }

    fn consume_loop(
        &mut self,
        domain: &PathConditionDomain,
        control: SemanticLoopControl,
    ) -> Result<(Bdd, Bdd), SemanticFoldError> {
        let (break_transfer, continue_transfer) = match control {
            SemanticLoopControl::Region(region) => (
                SemanticTransfer::Break(region),
                SemanticTransfer::Continue(region),
            ),
            SemanticLoopControl::Label(label) => (
                SemanticTransfer::BreakLabel(label),
                SemanticTransfer::ContinueLabel(label),
            ),
        };
        Ok((
            self.abrupt
                .remove(&break_transfer)
                .unwrap_or_else(|| domain.bdd.falsity()),
            self.abrupt
                .remove(&continue_transfer)
                .unwrap_or_else(|| domain.bdd.falsity()),
        ))
    }
}

impl CompletionDomain for PathConditionDomain {
    type State = PathCompletion;
    type Error = SemanticFoldError;

    fn normal(&self) -> Result<Self::State, Self::Error> {
        Ok(PathCompletion::normal(self))
    }

    fn no_return_call(&self) -> Result<Self::State, Self::Error> {
        Ok(PathCompletion::abrupt(self, SemanticTransfer::Throw))
    }

    fn leave(&self, leave: &SemanticLeave) -> Result<Self::State, Self::Error> {
        Ok(PathCompletion::abrupt(
            self,
            SemanticTransfer::from_leave(leave),
        ))
    }

    fn sequence(
        &self,
        children: impl IntoIterator<Item = Self::State>,
    ) -> Result<Self::State, Self::Error> {
        let mut result = PathCompletion::normal(self);
        for child in children {
            let entry = result.normal;
            let child = child.gate(self, entry)?;
            PathCompletion::merge_abrupt(self, &mut result.abrupt, child.abrupt)?;
            result.normal = child.normal;
            if result.normal.is_false() {
                break;
            }
        }
        Ok(result)
    }

    fn branch(
        &self,
        condition: &SemanticPredicate,
        then_state: Self::State,
        else_state: Option<Self::State>,
    ) -> Result<Self::State, Self::Error> {
        if self.is_volatile(condition) {
            return PathCompletion::alternatives(
                self,
                [
                    then_state,
                    else_state.unwrap_or_else(|| PathCompletion::normal(self)),
                ],
            );
        }
        let condition = self.bdd.compile(&self.predicate_expression(condition)?)?;
        let when_false = self.bdd.not(condition)?;
        PathCompletion::alternatives(
            self,
            [
                then_state.gate(self, condition)?,
                else_state
                    .unwrap_or_else(|| PathCompletion::normal(self))
                    .gate(self, when_false)?,
            ],
        )
    }

    fn loop_node(
        &self,
        control: SemanticLoopControl,
        kind: SemanticLoopKind,
        condition: &SemanticPredicate,
        setup: Self::State,
        mut body: Self::State,
    ) -> Result<Self::State, Self::Error> {
        let (break_path, continue_path) = body.consume_loop(self, control)?;
        let condition_true = condition.constant_value() == Some(true);
        let condition_false = condition.constant_value() == Some(false);
        let mut result = PathCompletion {
            normal: self.bdd.falsity(),
            abrupt: BTreeMap::new(),
        };

        if kind == SemanticLoopKind::PostTested {
            PathCompletion::merge_abrupt(self, &mut result.abrupt, body.abrupt)?;
            let reaches_test = self.bdd.or(body.normal, continue_path)?;
            let setup = setup.gate(self, reaches_test)?;
            PathCompletion::merge_abrupt(self, &mut result.abrupt, setup.abrupt)?;
            result.normal = if !break_path.is_false()
                || (!reaches_test.is_false() && !setup.normal.is_false() && !condition_true)
            {
                self.bdd.truth()
            } else {
                self.bdd.falsity()
            };
            return Ok(result);
        }

        PathCompletion::merge_abrupt(self, &mut result.abrupt, setup.abrupt)?;
        if setup.normal.is_false() {
            return Ok(result);
        }
        if kind == SemanticLoopKind::PreTested && condition_false {
            result.normal = setup.normal;
            return Ok(result);
        }
        body = body.gate(self, setup.normal)?;
        PathCompletion::merge_abrupt(self, &mut result.abrupt, body.abrupt)?;
        result.normal = match kind {
            SemanticLoopKind::PreTested if !condition_true || !break_path.is_false() => {
                setup.normal
            }
            SemanticLoopKind::Endless if !break_path.is_false() => setup.normal,
            SemanticLoopKind::PreTested | SemanticLoopKind::Endless => self.bdd.falsity(),
            SemanticLoopKind::PostTested => unreachable!(),
        };
        Ok(result)
    }

    fn for_node(
        &self,
        control: SemanticLoopControl,
        condition: &SemanticPredicate,
        mut body: Self::State,
    ) -> Result<Self::State, Self::Error> {
        let (break_path, _) = body.consume_loop(self, control)?;
        body.normal = if condition.constant_value() != Some(true) || !break_path.is_false() {
            self.bdd.truth()
        } else {
            self.bdd.falsity()
        };
        Ok(body)
    }

    fn for_each_node(
        &self,
        control: SemanticLoopControl,
        mut body: Self::State,
    ) -> Result<Self::State, Self::Error> {
        let _ = body.consume_loop(self, control)?;
        body.normal = self.bdd.truth();
        Ok(body)
    }

    fn switch_node(
        &self,
        region: Option<crate::ir::RegionId>,
        has_default: bool,
        cases: impl IntoIterator<Item = Self::State>,
    ) -> Result<Self::State, Self::Error> {
        let mut result = PathCompletion {
            normal: self.bdd.falsity(),
            abrupt: BTreeMap::new(),
        };
        for case in cases {
            result.normal = if region.is_some() {
                case.normal
            } else {
                self.bdd.or(result.normal, case.normal)?
            };
            PathCompletion::merge_abrupt(self, &mut result.abrupt, case.abrupt)?;
        }
        let break_path = region
            .and_then(|region| result.abrupt.remove(&SemanticTransfer::Break(region)))
            .unwrap_or_else(|| self.bdd.falsity());
        if !has_default || !result.normal.is_false() || !break_path.is_false() {
            result.normal = self.bdd.truth();
        }
        Ok(result)
    }

    fn try_node(
        &self,
        catches: usize,
        has_finally: bool,
        mut children: impl DoubleEndedIterator<Item = Self::State>,
    ) -> Result<Self::State, Self::Error> {
        let finally = has_finally.then(|| children.next_back().expect("finally child"));
        let protected = PathCompletion::alternatives(self, children.take(catches + 1))?;
        let Some(finally) = finally else {
            return Ok(protected);
        };
        let mut result = PathCompletion {
            normal: self.bdd.and(protected.normal, finally.normal)?,
            abrupt: finally.abrupt,
        };
        let protected_abrupt = protected
            .abrupt
            .into_iter()
            .map(|(transfer, condition)| Ok((transfer, self.bdd.and(condition, finally.normal)?)))
            .collect::<Result<BTreeMap<_, _>, SemanticFoldError>>()?;
        PathCompletion::merge_abrupt(self, &mut result.abrupt, protected_abrupt)?;
        Ok(result)
    }

    fn synchronized(&self, body: Self::State) -> Result<Self::State, Self::Error> {
        Ok(body)
    }

    fn label(
        &self,
        label: SemanticLabel,
        mut body: Self::State,
    ) -> Result<Self::State, Self::Error> {
        if let Some(break_path) = body.abrupt.remove(&SemanticTransfer::BreakLabel(label)) {
            body.normal = self.bdd.or(body.normal, break_path)?;
        }
        Ok(body)
    }
}

struct PredicateFact {
    predicate: SemanticPredicate,
    value: Option<Bdd>,
    changed: bool,
}

impl PredicateFact {
    fn unchanged(predicate: SemanticPredicate) -> Self {
        Self {
            predicate,
            value: None,
            changed: false,
        }
    }

    fn known(predicate: SemanticPredicate, value: Bdd) -> Self {
        Self {
            predicate,
            value: Some(value),
            changed: false,
        }
    }
}

struct PathConditionReduction<'a> {
    domain: PathConditionDomain,
    types: &'a SourceTypeEnvironment,
    changed: bool,
}

impl<'a> PathConditionReduction<'a> {
    fn new(domain: PathConditionDomain, types: &'a SourceTypeEnvironment) -> Self {
        Self {
            domain,
            types,
            changed: false,
        }
    }

    fn apply(&mut self, root: &SemanticNode) -> Result<SemanticNode, SemanticFoldError> {
        let mut tasks = vec![ReductionTask::Visit {
            node: root,
            care: self.domain.truth(),
            known: BooleanState::default(),
        }];
        let mut results = Vec::new();
        while let Some(task) = tasks.pop() {
            match task {
                ReductionTask::Visit { node, care, known } => match node {
                    SemanticNode::Sequence(children) => {
                        let mut inputs = Vec::with_capacity(children.len());
                        // Only value selections and assignment elimination need
                        // the incoming facts at a leaf or statement block.
                        let end = children
                            .iter()
                            .rposition(|node| match node {
                                SemanticNode::Empty => false,
                                SemanticNode::Leave(leave) => {
                                    self.domain.lexical_selections
                                        && leave
                                            .value()
                                            .is_some_and(PathSelections::contains_select)
                                }
                                SemanticNode::BasicBlock(block) => {
                                    self.domain.has_assignments
                                        || (self.domain.lexical_selections
                                            && block
                                                .statements
                                                .iter()
                                                .any(PathSelections::statement_contains_select))
                                }
                                _ => true,
                            })
                            .map_or(0, |index| index + 1);
                        if let Some((_, prefix)) = children[..end].split_last() {
                            let mut next = (care, known);
                            for child in prefix {
                                inputs.push((next.0, next.1.clone()));
                                next = self.domain.after_child(child, next.0, next.1)?;
                            }
                            inputs.push(next);
                        }
                        inputs.resize_with(children.len(), || (care, BooleanState::default()));
                        tasks.push(ReductionTask::Rebuild(ReductionFrame::Sequence(
                            children.len(),
                        )));
                        tasks.extend(children.iter().zip(inputs).rev().map(
                            |(node, (care, known))| ReductionTask::Visit { node, care, known },
                        ));
                    }
                    SemanticNode::If {
                        condition,
                        then_node,
                        else_node,
                    } => {
                        let site = condition.site;
                        let condition = condition.value.clone();
                        let when_true_state =
                            self.domain.assume_variables(&known, &condition, true);
                        let when_false_state =
                            self.domain.assume_variables(&known, &condition, false);
                        let fact = self.domain.simplify(condition, care);
                        self.changed |= fact.changed;
                        let when_true = self.domain.assume(care, fact.value, true);
                        let when_false = self.domain.assume(care, fact.value, false);
                        let has_else = else_node.is_some();
                        tasks.push(ReductionTask::Rebuild(ReductionFrame::If {
                            condition: crate::ir::SemanticOperand {
                                site,
                                value: fact.predicate,
                            },
                            has_else,
                        }));
                        if let Some(node) = else_node {
                            tasks.push(ReductionTask::Visit {
                                node,
                                care: when_false,
                                known: when_false_state,
                            });
                        }
                        tasks.push(ReductionTask::Visit {
                            node: then_node,
                            care: when_true,
                            known: when_true_state,
                        });
                    }
                    SemanticNode::Loop {
                        control,
                        header,
                        kind,
                        test,
                        body,
                    } => {
                        let site = test.condition.site;
                        let condition = test.condition.value.clone();
                        let mut header_state = known.clone();
                        self.domain.invalidate_after(&mut header_state, &test.setup);
                        self.domain.invalidate_after(&mut header_state, body);
                        let mut body_state = header_state.clone();
                        if *kind == SemanticLoopKind::PreTested {
                            body_state =
                                self.domain.assume_variables(&body_state, &condition, true);
                        }
                        let fact = self.domain.simplify(condition, care);
                        self.changed |= fact.changed;
                        let body_care = if *kind == SemanticLoopKind::PreTested {
                            self.domain.assume(care, fact.value, true)
                        } else {
                            care
                        };
                        tasks.push(ReductionTask::Rebuild(ReductionFrame::Loop {
                            control: *control,
                            header: *header,
                            kind: *kind,
                            condition: crate::ir::SemanticOperand {
                                site,
                                value: fact.predicate,
                            },
                        }));
                        tasks.push(ReductionTask::Visit {
                            node: body,
                            care: body_care,
                            known: body_state,
                        });
                        tasks.push(ReductionTask::Visit {
                            node: &test.setup,
                            care,
                            known: header_state,
                        });
                    }
                    SemanticNode::For {
                        control,
                        init,
                        condition,
                        update,
                        body,
                    } => {
                        let site = condition.site;
                        let condition = condition.value.clone();
                        let mut header_state = known.clone();
                        self.domain.invalidate_after(&mut header_state, body);
                        self.domain
                            .invalidate_after_statement(&mut header_state, update);
                        let body_state =
                            self.domain
                                .assume_variables(&header_state, &condition, true);
                        let fact = self.domain.simplify(condition, care);
                        self.changed |= fact.changed;
                        let body_care = self.domain.assume(care, fact.value, true);
                        tasks.push(ReductionTask::Rebuild(ReductionFrame::For {
                            control: *control,
                            init,
                            condition: crate::ir::SemanticOperand {
                                site,
                                value: fact.predicate,
                            },
                            update,
                        }));
                        tasks.push(ReductionTask::Visit {
                            node: body,
                            care: body_care,
                            known: body_state,
                        });
                    }
                    SemanticNode::ForEach {
                        control,
                        variable,
                        iterable,
                        body,
                    } => {
                        let mut body_state = known;
                        self.domain.invalidate_after(&mut body_state, body);
                        tasks.push(ReductionTask::Rebuild(ReductionFrame::ForEach {
                            control: *control,
                            variable,
                            iterable,
                        }));
                        tasks.push(ReductionTask::Visit {
                            node: body,
                            care,
                            known: body_state,
                        });
                    }
                    SemanticNode::Switch {
                        region,
                        selector,
                        cases,
                    } => {
                        tasks.push(ReductionTask::Rebuild(ReductionFrame::Switch {
                            region: *region,
                            selector,
                            cases,
                        }));
                        let mut arm_state = known;
                        if region.is_some() {
                            // A lexical arm can inherit writes via fallthrough.
                            for case in cases {
                                self.domain.invalidate_after(&mut arm_state, &case.body);
                            }
                        }
                        tasks.extend(cases.iter().rev().map(|case| ReductionTask::Visit {
                            node: &case.body,
                            care,
                            known: arm_state.clone(),
                        }));
                    }
                    SemanticNode::Try {
                        region,
                        body,
                        catches,
                        finally,
                    } => {
                        tasks.push(ReductionTask::Rebuild(ReductionFrame::Try {
                            region: *region,
                            catches,
                            finally_region: finally.as_ref().map(|f| f.region),
                        }));
                        // An exception can observe any completed write in the try.
                        // Finally also observes changes made by a selected catch.
                        let mut catch_state = known.clone();
                        self.domain.invalidate_after(&mut catch_state, body);
                        if let Some(finally) = finally {
                            let mut exit_state = catch_state.clone();
                            for catch in catches {
                                self.domain.invalidate_after(&mut exit_state, &catch.body);
                            }
                            tasks.push(ReductionTask::Visit {
                                node: &finally.body,
                                care,
                                known: exit_state,
                            });
                        }
                        tasks.extend(catches.iter().rev().map(|catch| ReductionTask::Visit {
                            node: &catch.body,
                            care,
                            known: catch_state.clone(),
                        }));
                        tasks.push(ReductionTask::Visit {
                            node: body,
                            care,
                            known,
                        });
                    }
                    SemanticNode::Synchronized { region, lock, body } => {
                        tasks.push(ReductionTask::Rebuild(ReductionFrame::Synchronized {
                            region: *region,
                            lock,
                        }));
                        tasks.push(ReductionTask::Visit {
                            node: body,
                            care,
                            known,
                        });
                    }
                    SemanticNode::BasicBlock(block) => {
                        let mut block = block.clone();
                        if !known.values.is_empty() {
                            let mut known = known;
                            block.statements.retain(|statement| {
                                if BooleanAssignment::analyze(statement).is_some_and(|assignment| {
                                    known.proves(assignment.variable, assignment.value)
                                }) {
                                    self.changed = true;
                                    return false;
                                }
                                self.domain
                                    .invalidate_after_statement(&mut known, statement);
                                true
                            });
                        }
                        {
                            let mut selections =
                                PathSelections::new(&self.domain, self.types, care);
                            for statement in &mut block.statements {
                                if PathSelections::statement_contains_select(statement) {
                                    SemanticInstructions::transform_statement(
                                        statement,
                                        &mut selections,
                                    )?;
                                }
                            }
                            self.changed |= selections.changed;
                        }
                        results.push(SemanticNode::BasicBlock(block));
                    }
                    SemanticNode::Leave(leave) => {
                        let mut leave = leave.clone();
                        if leave.condition.is_none() {
                            if let Some(value) = leave
                                .value_mut()
                                .filter(|value| PathSelections::contains_select(value))
                            {
                                let mut selections =
                                    PathSelections::new(&self.domain, self.types, care);
                                SemanticInstructions::transform_expression(value, &mut selections)?;
                                self.changed |= selections.changed;
                            }
                        }
                        results.push(SemanticNode::Leave(leave));
                    }
                    SemanticNode::Label { label, body } => {
                        tasks.push(ReductionTask::Rebuild(ReductionFrame::Label(*label)));
                        tasks.push(ReductionTask::Visit {
                            node: body,
                            care,
                            known,
                        });
                    }
                    node => results.push(node.clone()),
                },
                ReductionTask::Rebuild(frame) => {
                    let count = frame.child_count();
                    let start = results
                        .len()
                        .checked_sub(count)
                        .ok_or(SemanticFoldError::MalformedWorkStack)?;
                    let node = frame.rebuild(results.drain(start..), self)?;
                    results.push(node);
                }
            }
        }
        if results.len() != 1 {
            return Err(SemanticFoldError::MalformedWorkStack);
        }
        results.pop().ok_or(SemanticFoldError::MalformedWorkStack)
    }

    fn cluster_conditions(
        &mut self,
        children: impl ExactSizeIterator<Item = SemanticNode>,
    ) -> Result<Vec<SemanticNode>, SemanticFoldError> {
        let mut clustered = Vec::with_capacity(children.len());
        for child in children {
            let Some(previous) = clustered.pop() else {
                clustered.push(child);
                continue;
            };
            match GuardedBranch::merge_complement(&self.domain, previous, child)? {
                Ok(merged) => {
                    self.changed = true;
                    clustered.push(merged);
                }
                Err((previous, child)) => {
                    clustered.push(previous);
                    clustered.push(child);
                }
            }
        }
        Ok(clustered)
    }
}

struct PathSelections<'a> {
    domain: &'a PathConditionDomain,
    types: &'a SourceTypeEnvironment,
    care: Bdd,
    changed: bool,
}

impl<'a> PathSelections<'a> {
    fn new(domain: &'a PathConditionDomain, types: &'a SourceTypeEnvironment, care: Bdd) -> Self {
        Self {
            domain,
            types,
            care,
            changed: false,
        }
    }

    fn contains_select(value: &SemanticExpression) -> bool {
        match value {
            SemanticExpression::Select { .. } => true,
            SemanticExpression::Operation(operation) => operation.contains_select(),
            SemanticExpression::Register(_) | SemanticExpression::Literal(_) => false,
        }
    }

    fn statement_contains_select(statement: &crate::ir::SemanticStatement) -> bool {
        match &statement.kind {
            SemanticStatementKind::Instruction(operation) => operation.contains_select(),
            SemanticStatementKind::Definition { value, .. } => Self::contains_select(value),
        }
    }

    fn is_int(&self, value: &SemanticExpression) -> bool {
        // An arm can itself be a join. Check both sides rather than
        // inferring the type from one arbitrarily chosen leaf. Limit
        // repeated inspection when simplifying deep chains bottom-up.
        let mut pending = smallvec::SmallVec::<[&SemanticExpression; 4]>::new();
        pending.push(value);
        for _ in 0..128 {
            let Some(value) = pending.pop() else {
                return true;
            };
            let ty = match value {
                SemanticExpression::Register(register) => self.types.register_type(register).ok(),
                SemanticExpression::Literal(literal) => Some(&literal.ty),
                SemanticExpression::Operation(operation) => operation
                    .result
                    .as_ref()
                    .and_then(|result| self.types.register_type(result).ok()),
                SemanticExpression::Select {
                    when_true,
                    when_false,
                    ..
                } => {
                    pending.push(when_true);
                    pending.push(when_false);
                    continue;
                }
            };
            if ty != Some(&ArgType::INT) {
                return false;
            }
        }
        false
    }

    // The selected arm can rely on the enclosing test even when control
    // flow (a loop or switch, for example) prevents any lexical assumptions.
    // Work with the comparison at this occurrence, since different copies
    // of one instruction can have different substituted operands.
    fn restrict_arm(
        &mut self,
        outer: &SemanticPredicate,
        outcome: bool,
        value: SemanticExpression,
    ) -> SemanticExpression {
        let SemanticExpression::Select {
            condition,
            when_true,
            when_false,
        } = value
        else {
            return value;
        };
        let known = |condition: &SemanticPredicate| {
            let (SemanticPredicate::Test(inner), negated) = condition.without_negations() else {
                return None;
            };
            let inner = ComparisonTest::analyze(inner, self.types)?;
            let mut pending = smallvec::SmallVec::<[(&SemanticPredicate, bool); 4]>::new();
            pending.push((outer, outcome));
            while let Some((test, truth)) = pending.pop() {
                let (test, inverted) = test.without_negations();
                let truth = truth != inverted;
                match test {
                    SemanticPredicate::And(terms) | SemanticPredicate::Or(terms)
                        if truth == matches!(test, SemanticPredicate::And(_)) =>
                    {
                        pending.extend(terms.iter().map(|term| (term, truth)));
                    }
                    SemanticPredicate::Test(test) => {
                        if let Some(proven) = ComparisonTest::analyze(test, self.types) {
                            if proven.atom == inner.atom {
                                return Some(truth ^ proven.polarity ^ inner.polarity ^ negated);
                            }
                        }
                    }
                    _ => {}
                }
            }
            None
        };
        if let Some(take_true) = known(&condition) {
            self.changed = true;
            return if take_true { *when_true } else { *when_false };
        }
        SemanticExpression::Select {
            condition,
            when_true,
            when_false,
        }
    }

    fn outcome(&self, condition: &SemanticPredicate) -> Option<bool> {
        if self.care.is_true()
            || self.care.is_false()
            || self.domain.is_volatile(condition)
            || !condition.effects().is_pure()
        {
            return None;
        }
        // A join can select on a whole short-circuit expression. In
        // non-lexical regions every leaf must still identify the same
        // original comparison, including copies in separate arms.
        if !self.domain.lexical_selections
            && (!self.domain.consistent_tests
                || !condition.symbols().iter().all(|symbol| {
                    let BoolVariable::Instruction(id) = symbol else {
                        return false;
                    };
                    self.domain
                        .tests
                        .get(id)
                        .and_then(|test| ComparisonTest::analyze(test, self.types))
                        .is_some()
                }))
        {
            return None;
        }
        let expression = self.domain.predicate_expression(condition).ok()?;
        let value = self.domain.bdd.compile(&expression).ok()?;
        let care = self.domain.selection_care(self.care)?;
        if care.is_false() {
            return None;
        }
        let constrained = self.domain.bdd.constrain(value, care).ok()?;
        if constrained.is_true() {
            Some(true)
        } else if constrained.is_false() {
            Some(false)
        } else {
            None
        }
    }
}

impl SemanticExpressionTransform for PathSelections<'_> {
    fn visits_registers(&self) -> bool {
        false
    }

    fn transform_select(
        &mut self,
        condition: SemanticPredicate,
        when_true: SemanticExpression,
        when_false: SemanticExpression,
    ) -> SemanticExpression {
        if self.is_int(&when_true) && self.is_int(&when_false) {
            if let Some(take_true) = self.outcome(&condition) {
                self.changed = true;
                return if take_true { when_true } else { when_false };
            }
        }
        let when_true = self.restrict_arm(&condition, true, when_true);
        let when_false = self.restrict_arm(&condition, false, when_false);
        SemanticExpression::select(condition, when_true, when_false)
    }
}

struct GuardedBranch {
    condition: SemanticPredicate,
    body: SemanticNode,
}

impl GuardedBranch {
    fn merge_complement(
        domain: &PathConditionDomain,
        left: SemanticNode,
        right: SemanticNode,
    ) -> Result<Result<SemanticNode, (SemanticNode, SemanticNode)>, SemanticFoldError> {
        let left = match Self::extract(left) {
            Ok(branch) => branch,
            Err(left) => return Ok(Err((left, right))),
        };
        let right = match Self::extract(right) {
            Ok(branch) => branch,
            Err(right) => return Ok(Err((left.into_node(), right))),
        };
        if !domain.complements(&left.condition, &right.condition)? {
            return Ok(Err((left.into_node(), right.into_node())));
        }
        Ok(Ok(SemanticNode::branch(
            left.condition,
            left.body,
            Some(right.body),
        )))
    }

    fn extract(node: SemanticNode) -> Result<Self, SemanticNode> {
        let SemanticNode::If {
            condition,
            then_node,
            else_node: None,
        } = node
        else {
            return Err(node);
        };
        let outer = condition.into_inner();
        match Self::extract(*then_node) {
            Ok(inner) => Ok(Self {
                condition: SemanticPredicate::And(vec![outer, inner.condition]),
                body: inner.body,
            }),
            Err(body) => Ok(Self {
                condition: outer,
                body,
            }),
        }
    }

    fn into_node(self) -> SemanticNode {
        SemanticNode::branch(self.condition, self.body, None)
    }
}

enum PredicateTask {
    Visit(BoolExpr),
    Not,
    Junction { count: usize, conjunction: bool },
}

enum ReductionTask<'a> {
    Visit {
        node: &'a SemanticNode,
        care: Bdd,
        known: BooleanState,
    },
    Rebuild(ReductionFrame<'a>),
}

enum ReductionFrame<'a> {
    Sequence(usize),
    If {
        condition: crate::ir::SemanticOperand<SemanticPredicate>,
        has_else: bool,
    },
    Loop {
        control: crate::ir::SemanticLoopControl,
        header: Option<crate::ir::BlockId>,
        kind: SemanticLoopKind,
        condition: crate::ir::SemanticOperand<SemanticPredicate>,
    },
    For {
        control: crate::ir::SemanticLoopControl,
        init: &'a crate::ir::SemanticStatement,
        condition: crate::ir::SemanticOperand<SemanticPredicate>,
        update: &'a crate::ir::SemanticStatement,
    },
    ForEach {
        control: crate::ir::SemanticLoopControl,
        variable: &'a crate::ir::RegisterArg,
        iterable: &'a crate::ir::SemanticOperand<crate::ir::SemanticExpression>,
    },
    Switch {
        region: Option<crate::ir::RegionId>,
        selector: &'a crate::ir::SemanticOperand<crate::ir::SemanticExpression>,
        cases: &'a [SemanticSwitchCase],
    },
    Try {
        region: crate::ir::RegionId,
        catches: &'a [SemanticCatch],
        finally_region: Option<crate::ir::RegionId>,
    },
    Synchronized {
        region: crate::ir::RegionId,
        lock: &'a crate::ir::SemanticOperand<crate::ir::SemanticExpression>,
    },
    Label(crate::ir::SemanticLabel),
}

impl ReductionFrame<'_> {
    fn child_count(&self) -> usize {
        match self {
            Self::Sequence(count) => *count,
            Self::If { has_else, .. } => 1 + usize::from(*has_else),
            Self::Loop { .. } => 2,
            Self::For { .. }
            | Self::ForEach { .. }
            | Self::Synchronized { .. }
            | Self::Label(_) => 1,
            Self::Switch { cases, .. } => cases.len(),
            Self::Try {
                catches,
                finally_region,
                ..
            } => 1 + catches.len() + usize::from(finally_region.is_some()),
        }
    }

    fn rebuild(
        self,
        mut children: impl ExactSizeIterator<Item = SemanticNode>,
        reduction: &mut PathConditionReduction<'_>,
    ) -> Result<SemanticNode, SemanticFoldError> {
        if children.len() != self.child_count() {
            return Err(SemanticFoldError::MalformedWorkStack);
        }
        let node = match self {
            Self::Sequence(_) => {
                SemanticNode::sequence(reduction.cluster_conditions(children.by_ref())?)
            }
            Self::If {
                condition,
                has_else,
            } => SemanticNode::branch(
                condition.into_inner(),
                Self::child(&mut children)?,
                has_else.then(|| Self::child(&mut children)).transpose()?,
            ),
            Self::Loop {
                control,
                header,
                kind,
                condition,
            } => SemanticNode::Loop {
                control,
                header,
                kind,
                test: crate::ir::SemanticLoopTest {
                    setup: Box::new(Self::child(&mut children)?),
                    condition,
                },
                body: Box::new(Self::child(&mut children)?),
            },
            Self::For {
                control,
                init,
                condition,
                update,
            } => SemanticNode::For {
                control,
                init: Box::new(init.clone()),
                condition,
                update: Box::new(update.clone()),
                body: Box::new(Self::child(&mut children)?),
            },
            Self::ForEach {
                control,
                variable,
                iterable,
            } => SemanticNode::ForEach {
                control,
                variable: variable.clone(),
                iterable: iterable.clone(),
                body: Box::new(Self::child(&mut children)?),
            },
            Self::Switch {
                region,
                selector,
                cases,
            } => SemanticNode::Switch {
                region,
                selector: selector.clone(),
                cases: cases
                    .iter()
                    .map(|case| {
                        Ok(SemanticSwitchCase {
                            values: case.values.clone(),
                            is_default: case.is_default,
                            body: Self::child(&mut children)?,
                        })
                    })
                    .collect::<Result<Vec<_>, SemanticFoldError>>()?,
            },
            Self::Try {
                region,
                catches,
                finally_region,
            } => {
                let body = Self::child(&mut children)?;
                let catches = catches
                    .iter()
                    .map(|catch| {
                        Ok(SemanticCatch {
                            region: catch.region,
                            exception_types: catch.exception_types.clone(),
                            exception_value: catch.exception_value.clone(),
                            body: Self::child(&mut children)?,
                        })
                    })
                    .collect::<Result<Vec<_>, SemanticFoldError>>()?;
                let finally = match finally_region {
                    Some(region) => Some(SemanticFinally {
                        region,
                        body: Box::new(Self::child(&mut children)?),
                    }),
                    None => None,
                };
                SemanticNode::Try {
                    region,
                    body: Box::new(body),
                    catches,
                    finally,
                }
            }
            Self::Synchronized { region, lock } => SemanticNode::Synchronized {
                region,
                lock: lock.clone(),

                body: Box::new(Self::child(&mut children)?),
            },
            Self::Label(label) => SemanticNode::Label {
                label,
                body: Box::new(Self::child(&mut children)?),
            },
        };
        if children.next().is_some() {
            return Err(SemanticFoldError::MalformedWorkStack);
        }
        Ok(node)
    }

    fn child(
        children: &mut impl Iterator<Item = SemanticNode>,
    ) -> Result<SemanticNode, SemanticFoldError> {
        children.next().ok_or(SemanticFoldError::MalformedWorkStack)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{InsnNode, LiteralArg, RegisterArg};

    fn comparison(id: usize, operator: IfOp) -> SemanticOperation {
        let mut instruction = InsnNode::new(InsnType::If, 0);
        instruction.id = InstructionId::new(id);
        instruction.payload.if_op = Some(operator);
        SemanticOperation::from_parts(
            instruction,
            vec![
                SemanticExpression::Register(RegisterArg::new_ssa(3, 1, ArgType::INT)),
                SemanticExpression::Literal(LiteralArg::int(0)),
            ],
            None,
        )
    }

    #[test]
    fn comparison_congruence_normalizes_complementary_relations() {
        let types = SourceTypeEnvironment::default();
        let greater = ComparisonTest::analyze(&comparison(1, IfOp::Gt), &types).unwrap();
        let less_or_equal = ComparisonTest::analyze(&comparison(2, IfOp::Le), &types).unwrap();

        assert_eq!(greater.atom, less_or_equal.atom);
        assert_ne!(greater.polarity, less_or_equal.polarity);
    }

    #[test]
    fn earlier_case_normal_completion_exits_only_independent_dispatch() {
        let types = SourceTypeEnvironment::default();
        let domain =
            PathConditionDomain::new(PredicateCatalog::collect(&SemanticNode::Empty), &types);
        let cases = || {
            [
                PathCompletion::normal(&domain),
                PathCompletion::abrupt(&domain, SemanticTransfer::Return),
            ]
        };
        let owned = domain
            .switch_node(Some(crate::ir::RegionId::new(1)), true, cases())
            .unwrap();
        assert!(owned.normal.is_false());
        let independent = domain.switch_node(None, true, cases()).unwrap();
        assert!(independent.normal.is_true());
    }
}

#[cfg(test)]
#[path = "../../../../tests/internal/path_condition_inputs.rs"]
mod path_condition_inputs;
