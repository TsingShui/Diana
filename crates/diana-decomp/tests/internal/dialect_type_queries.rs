use super::*;
use crate::ir::{InsnArg, InsnNode, LiteralArg};

fn control_comparison(left: InsnArg, right: i32) -> SemanticPredicate {
    SemanticPredicate::Test(
        SemanticOperation::from_instruction(InsnNode::if_cmp(
            IfOp::Ne,
            left,
            InsnArg::Lit(LiteralArg::int(right)),
            0,
        ))
        .unwrap(),
    )
}

fn missing_comparison() -> SemanticPredicate {
    SemanticPredicate::Test(
        SemanticOperation::from_instruction(InsnNode::new(InsnType::If, 0)).unwrap(),
    )
}

#[test]
fn control_predicate_keeps_an_effectful_prefix_with_a_decisive_outcome() {
    let owner = ArgType::object("fixture/Effects");
    let mut dialect = DexJavaDialect::new(
        true,
        None,
        &[],
        &[],
        &SourceTypeEnvironment::default(),
        BTreeMap::from([(owner.clone(), JavaType::source_class("Effects"))]),
        Arc::new(JavaMemberNames::default()),
    )
    .unwrap();
    let mut gate = InsnNode::invoke(InvokeType::Static, 0, vec![]);
    gate.payload.reference = Some(Arc::new(MemberReference::Method(MethodReference {
        owner,
        name: "gate".to_owned(),
        descriptor: "()Z".parse().unwrap(),
    })));
    gate.result = Some(RegisterArg::new_ssa(0, 1, ArgType::BOOLEAN));
    let guard = SemanticPredicate::Or(vec![
        SemanticPredicate::Or(vec![
            control_comparison(InsnArg::Wrapped(Arc::new(gate)), 0),
            control_comparison(InsnArg::Lit(LiteralArg::int(-3)), -1),
        ]),
        missing_comparison(),
    ]);
    assert!(matches!(
        dialect.condition(&guard).unwrap(),
        JavaExpr::Binary { op: JavaBinaryOp::LogicalOr, left, right }
            if matches!(left.as_ref(), JavaExpr::Call { method, .. } if method.as_str() == "gate")
                && *right == JavaExpr::Literal(JavaLiteral::Boolean(true))
    ));
}

#[test]
fn changing_visible_supertypes_invalidates_previous_cast_evidence() {
    let left = ArgType::object("example/Left");
    let right = ArgType::object("example/Right");
    let left_source = JavaType::source_class("Left");
    let right_source = JavaType::source_class("Right");
    let dialect = DexJavaDialect::new(
        true,
        None,
        &[],
        &[],
        &SourceTypeEnvironment::default(),
        BTreeMap::from([
            (left.clone(), left_source.clone()),
            (right, right_source.clone()),
        ]),
        Arc::new(JavaMemberNames::default()),
    )
    .expect("static method");
    assert!(!dialect.source_assignable_to(&left_source, &right_source));
    let dialect = dialect.with_source_object_types(Arc::new(
        BTreeMap::from([(left, right_source.clone())]).into(),
    ));
    assert!(dialect.source_assignable_to(&left_source, &right_source));
    let dialect = dialect.with_source_object_types(Arc::default());
    assert!(!dialect.source_assignable_to(&left_source, &right_source));
}

#[test]
fn overload_applicability_uses_the_operands_of_each_call_site() {
    let object = ArgType::object("java/lang/Object");
    let specific = ArgType::object("example/Specific");
    let reference = |descriptor: &str| MethodReference {
        owner: ArgType::object("example/Calls"),
        name: "call".to_owned(),
        descriptor: descriptor.parse().unwrap(),
    };
    let selected = reference("(Ljava/lang/Object;Ljava/lang/Object;)V");
    let members = JavaMemberNames::default().with_overloads([
        selected.clone(),
        reference("(Lexample/Specific;Ljava/lang/Object;)V"),
        reference("(Ljava/lang/Object;Lexample/Specific;)V"),
        reference("(Lexample/Specific;Lexample/Specific;)V"),
    ]);
    let dialect = DexJavaDialect::new(
        true,
        None,
        &[],
        &[],
        &SourceTypeEnvironment::default(),
        BTreeMap::from([
            (object.clone(), JavaType::source_class("Object")),
            (specific, JavaType::source_class("Specific")),
        ]),
        Arc::new(members),
    )
    .unwrap();

    let any = Some(InvocationOperandType::Known(JavaType::source_class(
        "Object",
    )));
    let null = Some(InvocationOperandType::Null);
    let cast_types = [
        Some(JavaType::source_class("Object")),
        Some(JavaType::source_class("Object")),
    ];
    assert_eq!(
        dialect.overload_argument_casts(&selected, &mut [any.clone(), null.clone()], &cast_types),
        BTreeSet::from([1])
    );
    assert_eq!(
        dialect.overload_argument_casts(&selected, &mut [null.clone(), any], &cast_types),
        BTreeSet::from([0])
    );
    assert_eq!(
        dialect.overload_argument_casts(&selected, &mut [null.clone(), null], &cast_types),
        BTreeSet::from([0, 1])
    );
}
