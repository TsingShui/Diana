use super::*;
use crate::ir::{
    BlockId, InsnNode, LiteralArg, RegionId, RegisterArg, SemanticBlock, SemanticLeave,
    SemanticLeaveKind, SemanticOperand, SemanticStatement,
};

#[test]
fn opposite_floating_relations_keep_distinct_path_conditions() {
    let float = ArgType::Primitive(PrimitiveType::Float);
    let test = |operator| {
        let mut instruction = InsnNode::new(InsnType::If, 0);
        instruction.payload.if_op = Some(operator);
        SemanticOperation::from_parts(
            instruction,
            vec![
                SemanticExpression::Register(RegisterArg::new_ssa(0, 1, float.clone())),
                SemanticExpression::Register(RegisterArg::new_ssa(1, 1, float.clone())),
            ],
            None,
        )
    };
    let types = SourceTypeEnvironment::default();
    let less = ComparisonTest::analyze(&test(IfOp::Lt), &types).unwrap();
    let greater_or_equal = ComparisonTest::analyze(&test(IfOp::Ge), &types).unwrap();
    assert_ne!(less.atom, greater_or_equal.atom);
}

fn returned() -> SemanticNode {
    let region = RegionId::new(0);
    SemanticNode::Leave(SemanticLeave {
        site: None,
        condition: None,
        kind: SemanticLeaveKind::Return(None),
        edge: None,
        origin: None,
        source: region,
        destination: region,
        target: region,
        cleanup: Vec::new(),
    })
}

fn assignment(block: u32, value: i32, variable: &RegisterArg) -> SemanticNode {
    SemanticNode::BasicBlock(SemanticBlock {
        id: BlockId::new(block),
        statements: vec![SemanticStatement::definition(
            InstructionId::new(block as usize),
            variable.clone(),
            SemanticExpression::Literal(LiteralArg::int(value)),
        )],
    })
}

fn signed_test(id: usize, op: IfOp, left: SemanticExpression, right: i32) -> SemanticPredicate {
    let mut instruction = InsnNode::new(InsnType::If, 0);
    instruction.id = InstructionId::new(id);
    instruction.payload.if_op = Some(op);
    SemanticPredicate::Test(SemanticOperation::from_parts(
        instruction,
        vec![left, SemanticExpression::Literal(LiteralArg::int(right))],
        None,
    ))
}

fn integer(value: i32) -> SemanticExpression {
    SemanticExpression::Literal(LiteralArg::int(value))
}

#[test]
fn selected_return_value_uses_only_the_completing_ssa_path() {
    for version in [0, 1] {
        let mut old = RegisterArg::new_ssa(0, 0, ArgType::INT);
        old.code_var = Some(0);
        let mut read = old.clone();
        read.ssa_version = Some(version);
        let exits = SemanticNode::If {
            condition: SemanticOperand::new(signed_test(
                10,
                IfOp::Eq,
                SemanticExpression::Register(old),
                4,
            )),
            then_node: Box::new(returned()),
            else_node: None,
        };
        let mut last = returned();
        let SemanticNode::Leave(leave) = &mut last else {
            unreachable!()
        };
        leave.kind = SemanticLeaveKind::Return(Some(SemanticExpression::select(
            signed_test(11, IfOp::Ne, SemanticExpression::Register(read), 4),
            integer(12),
            integer(9),
        )));
        let mut root = SemanticNode::sequence([exits, last]);
        PathConditionSyntax
            .apply(&mut root, &SourceTypeEnvironment::default())
            .unwrap();
        let SemanticNode::Sequence(nodes) = root else {
            panic!("expected the return sequence")
        };
        let Some(SemanticNode::Leave(leave)) = nodes.last() else {
            panic!("expected the final return")
        };
        assert_eq!(
            leave.value().and_then(SemanticExpression::literal_value),
            (version == 0).then_some(12)
        );
    }
}

#[test]
fn selected_statement_ignores_an_impossible_literal_guard_arm() {
    let parameter = SemanticExpression::Register(RegisterArg::new_ssa(0, 0, ArgType::INT));
    let condition = SemanticPredicate::Or(vec![
        SemanticPredicate::And(vec![
            signed_test(20, IfOp::Le, parameter.clone(), 4),
            signed_test(21, IfOp::Eq, integer(-2), 1),
        ]),
        signed_test(22, IfOp::Gt, parameter.clone(), 4),
    ]);
    let mut root = SemanticNode::If {
        condition: SemanticOperand::new(condition),
        then_node: Box::new(SemanticNode::BasicBlock(SemanticBlock {
            id: BlockId::new(5),
            statements: vec![SemanticStatement::definition(
                InstructionId::new(30),
                RegisterArg::new_ssa(1, 0, ArgType::INT),
                SemanticExpression::select(
                    signed_test(23, IfOp::Le, parameter, 4),
                    integer(-2),
                    integer(-1),
                ),
            )],
        })),
        else_node: None,
    };
    PathConditionSyntax
        .apply(&mut root, &SourceTypeEnvironment::default())
        .unwrap();
    let SemanticNode::If { then_node, .. } = root else {
        panic!("expected the original guard")
    };
    let SemanticNode::BasicBlock(block) = then_node.as_ref() else {
        panic!("expected the guarded assignment")
    };
    assert_eq!(
        block.statements[0]
            .value()
            .and_then(SemanticExpression::literal_value),
        Some(-1)
    );
}

#[test]
fn selected_value_declines_a_reused_test_id_with_different_ssa_operands() {
    let test = |register| {
        signed_test(
            40,
            IfOp::Lt,
            SemanticExpression::Register(RegisterArg::new_ssa(register, 0, ArgType::INT)),
            0,
        )
    };
    let first = SemanticNode::If {
        condition: SemanticOperand::new(test(0)),
        then_node: Box::new(returned()),
        else_node: None,
    };
    let mut last = returned();
    let SemanticNode::Leave(leave) = &mut last else {
        unreachable!()
    };
    leave.kind = SemanticLeaveKind::Return(Some(SemanticExpression::select(
        test(1),
        integer(12),
        integer(9),
    )));
    let mut root = SemanticNode::sequence([first, last]);
    PathConditionSyntax
        .apply(&mut root, &SourceTypeEnvironment::default())
        .unwrap();
    let SemanticNode::Sequence(nodes) = root else {
        panic!("expected both statements")
    };
    let Some(SemanticNode::Leave(leave)) = nodes.last() else {
        panic!("expected the final return")
    };
    assert!(matches!(
        leave.value(),
        Some(SemanticExpression::Select { .. })
    ));
}

#[test]
fn only_the_completing_arm_can_invalidate_a_known_boolean() {
    let mut flag = RegisterArg::new(0, ArgType::BOOLEAN);
    flag.code_var = Some(0);
    let mut test = InsnNode::new(InsnType::If, 0);
    test.payload.if_op = Some(IfOp::Ne);
    let test = SemanticOperation::from_parts(
        test,
        vec![
            SemanticExpression::Register(flag.clone()),
            SemanticExpression::Literal(LiteralArg::int(0)),
        ],
        None,
    );
    for overwritten in [false, true] {
        let condition = SemanticNode::If {
            condition: SemanticOperand::new(SemanticPredicate::Test(test.clone())),
            then_node: Box::new(returned()),
            else_node: overwritten.then(|| Box::new(assignment(2, 1, &flag))),
        };
        let mut root = SemanticNode::Sequence(vec![condition, assignment(3, 0, &flag)]);
        PathConditionSyntax
            .apply(&mut root, &SourceTypeEnvironment::default())
            .unwrap();
        let SemanticNode::Sequence(children) = &root else {
            panic!("expected the guarded tail");
        };
        let Some(SemanticNode::BasicBlock(last)) = children.last() else {
            panic!("expected the final write block");
        };
        assert_eq!(last.id, BlockId::new(3));
        assert_eq!(last.statements.len(), usize::from(overwritten));
    }
}

#[test]
fn repeated_effectful_test_in_a_nested_select_remains_volatile() {
    let mut raw = InsnNode::new(InsnType::If, 0);
    raw.id = InstructionId::new(19);
    raw.payload.if_op = Some(IfOp::Ne);
    let read = SemanticOperation::from_parts(InsnNode::new(InsnType::Sget, 0), Vec::new(), None);
    let test = SemanticPredicate::Test(SemanticOperation::from_parts(
        raw,
        vec![
            SemanticExpression::Operation(read),
            SemanticExpression::Literal(LiteralArg::int(0)),
        ],
        None,
    ));
    let selected = SemanticExpression::select(
        test.clone(),
        SemanticExpression::Literal(LiteralArg::int(1)),
        SemanticExpression::Literal(LiteralArg::int(2)),
    );
    let wrapped =
        SemanticOperation::from_parts(InsnNode::new(InsnType::Move, 0), vec![selected], None);
    let block = SemanticNode::BasicBlock(SemanticBlock {
        id: BlockId::new(5),
        statements: vec![SemanticStatement::definition(
            InstructionId::new(31),
            RegisterArg::new(0, ArgType::INT),
            SemanticExpression::Operation(wrapped),
        )],
    });
    let root = SemanticNode::If {
        condition: SemanticOperand::new(test.clone()),
        then_node: Box::new(block),
        else_node: None,
    };
    let domain = PathConditionDomain::new(
        PredicateCatalog::collect(&root),
        &SourceTypeEnvironment::default(),
    );
    assert!(domain.is_volatile(&test));
}

#[test]
fn negated_complement_uses_the_representative_with_its_original_polarity() {
    let mut raw = InsnNode::new(InsnType::If, 0);
    raw.id = InstructionId::new(40);
    raw.payload.if_op = Some(IfOp::Gt);
    let comparison = SemanticOperation::from_parts(
        raw,
        vec![
            SemanticExpression::Register(RegisterArg::new_ssa(1, 0, ArgType::INT)),
            SemanticExpression::Register(RegisterArg::new_ssa(2, 0, ArgType::INT)),
        ],
        None,
    );
    let mut complement = comparison.clone();
    complement.id = InstructionId::new(41);
    complement.set_comparison_operator(IfOp::Le);
    let complement = SemanticPredicate::Test(complement);
    let root = SemanticNode::Sequence(vec![
        SemanticNode::If {
            condition: SemanticOperand::new(SemanticPredicate::Test(comparison)),
            then_node: Box::new(returned()),
            else_node: None,
        },
        SemanticNode::If {
            condition: SemanticOperand::new(complement.clone()),
            then_node: Box::new(returned()),
            else_node: None,
        },
    ]);
    let domain = PathConditionDomain::new(
        PredicateCatalog::collect(&root),
        &SourceTypeEnvironment::default(),
    );
    let expected = BoolExpr::instruction(InstructionId::new(40));
    assert_eq!(
        domain.predicate_expression(&complement).unwrap(),
        BoolExpr::not(expected.clone())
    );
    assert_eq!(
        domain
            .predicate_expression(&SemanticPredicate::Not(Box::new(complement)))
            .unwrap(),
        expected
    );
}
