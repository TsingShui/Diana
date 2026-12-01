use super::*;
use crate::language::java::{JavaCatch, JavaSwitchCase};

fn integer(value: i32) -> JavaExpr {
    JavaExpr::Literal(JavaLiteral::Integer(value))
}

fn assign(name: &JavaIdentifier, value: i32) -> JavaStmt {
    JavaStmt::Assign {
        target: JavaExpr::Name(name.clone()),
        op: JavaAssignOp::Assign,
        value: integer(value),
    }
}

fn local_value_flow(statement: impl FnOnce(&JavaIdentifier) -> JavaStmt) -> JavaMethodBody {
    let name = JavaIdentifier::from_hint("value");
    JavaMethodBody {
        root: JavaStmt::Block(vec![
            JavaStmt::Variable {
                ty: JavaType::Primitive(JavaPrimitiveType::Int),
                name: name.clone(),
                value: None,
            },
            assign(&name, 0),
            statement(&name),
            JavaStmt::Return(Some(JavaExpr::Name(name))),
        ]),
    }
}

fn rewritten_statement(mut body: JavaMethodBody) -> JavaStmt {
    DefiniteAssignment.apply(&mut body).unwrap();
    let JavaStmt::Block(mut statements) = body.root else {
        panic!("expected method block");
    };
    statements.remove(2)
}

fn switch_value_flow(first_arm: impl FnOnce(JavaStmt) -> Vec<JavaStmt>) -> JavaMethodBody {
    local_value_flow(|name| JavaStmt::Switch {
        label: None,
        selector: JavaExpr::Name(JavaIdentifier::from_hint("key")),
        cases: vec![
            JavaSwitchCase {
                labels: vec![integer(0)],
                is_default: false,
                body: first_arm(assign(name, 1)),
            },
            JavaSwitchCase {
                labels: vec![integer(1)],
                is_default: false,
                body: vec![assign(name, 0), JavaStmt::Break(None)],
            },
        ],
    })
}

fn switch_keeps_reset(body: JavaMethodBody) -> bool {
    let JavaStmt::Switch { cases, .. } = rewritten_statement(body) else {
        panic!("expected original switch");
    };
    matches!(cases[1].body.first(), Some(JavaStmt::Assign { .. }))
}

fn may_fail() -> JavaStmt {
    JavaStmt::Expression(JavaExpr::Call {
        receiver: None,
        owner: None,
        virtual_target: None,
        type_arguments: Vec::new(),
        method: JavaIdentifier::from_hint("mayFail"),
        args: vec![],
    })
}

fn handler(statements: Vec<JavaStmt>) -> JavaCatch {
    JavaCatch {
        types: vec![JavaType::source_class("java.lang.IllegalStateException")],
        variable: JavaIdentifier::from_hint("exception"),
        body: JavaStmt::Block(statements),
    }
}

#[test]
fn catch_reset_is_preserved_after_a_possible_protected_write() {
    let body = local_value_flow(|name| JavaStmt::Try {
        body: Box::new(JavaStmt::Block(vec![assign(name, 1), may_fail()])),
        catches: vec![handler(vec![assign(name, 0)])],
        finally: None,
    });
    let JavaStmt::Try { catches, .. } = rewritten_statement(body) else {
        panic!("expected original try");
    };
    let JavaStmt::Block(body) = &catches[0].body else {
        panic!("expected handler block");
    };
    assert!(matches!(body.as_slice(), [JavaStmt::Assign { .. }]));
}

#[test]
fn finally_reset_is_preserved_after_a_protected_or_handler_write() {
    let resets = [false, true].map(|write_in_handler| {
        let body = local_value_flow(|name| {
            let mut protected = Vec::new();
            let mut catches = Vec::new();
            if write_in_handler {
                catches.push(handler(vec![assign(name, 1)]));
            } else {
                protected.push(assign(name, 1));
            }
            protected.push(may_fail());
            JavaStmt::Try {
                body: Box::new(JavaStmt::Block(protected)),
                catches,
                finally: Some(Box::new(JavaStmt::Block(vec![assign(name, 0)]))),
            }
        });
        let JavaStmt::Try {
            finally: Some(finally),
            ..
        } = rewritten_statement(body)
        else {
            panic!("expected original finally");
        };
        let JavaStmt::Block(body) = finally.as_ref() else {
            panic!("expected finally block");
        };
        matches!(body.as_slice(), [JavaStmt::Assign { .. }])
    });
    assert_eq!(resets, [true, true], "protected and handler routes");
}

#[test]
fn switch_fallthrough_keeps_a_reset_that_is_redundant_on_direct_entry() {
    assert!(switch_keeps_reset(switch_value_flow(|write| vec![write])));
    assert!(!switch_keeps_reset(switch_value_flow(|write| vec![
        write,
        JavaStmt::Break(None)
    ])));
    assert!(!switch_keeps_reset(switch_value_flow(|write| vec![
        write,
        JavaStmt::Return(Some(JavaExpr::Literal(JavaLiteral::Integer(1))))
    ])));
}

#[test]
fn switch_fallthrough_includes_the_exit_from_a_labeled_case_body() {
    assert!(switch_keeps_reset(switch_value_flow(|write| {
        let label = JavaIdentifier::from_hint("exit");
        vec![JavaStmt::Labeled {
            label: label.clone(),
            body: Box::new(JavaStmt::Block(vec![write, JavaStmt::Break(Some(label))])),
        }]
    })));
    assert!(!switch_keeps_reset(switch_value_flow(|write| {
        vec![JavaStmt::Labeled {
            label: JavaIdentifier::from_hint("exit"),
            body: Box::new(JavaStmt::Block(vec![
                write,
                JavaStmt::Return(Some(JavaExpr::Literal(JavaLiteral::Integer(1)))),
            ])),
        }]
    })));
}

#[test]
fn joins_and_short_circuits_preserve_definite_assignment_across_word_boundaries() {
    let names: Vec<_> = (0..195)
        .map(|index| JavaIdentifier::from_hint(&format!("local{index}")))
        .collect();
    let name = |index: usize| JavaExpr::Name(names[index].clone());
    let condition = || JavaExpr::Name(JavaIdentifier::from_hint("condition"));
    let store = |index| JavaExpr::Assignment {
        target: Box::new(name(index)),
        op: JavaAssignOp::Assign,
        value: Box::new(JavaExpr::Literal(JavaLiteral::Boolean(true))),
    };
    let mut statements: Vec<_> = names
        .iter()
        .map(|name| JavaStmt::Variable {
            ty: JavaType::boolean(),
            name: name.clone(),
            value: None,
        })
        .collect();
    let branch = |omitted: usize| {
        Box::new(JavaStmt::Block(
            (0..names.len())
                .filter(|index| index % 3 != omitted)
                .map(|index| JavaStmt::Expression(store(index)))
                .collect(),
        ))
    };
    statements.push(JavaStmt::If {
        condition: condition(),
        then_stmt: branch(1),
        else_stmt: Some(branch(2)),
    });
    // Both selected operands write local127. Short-circuit evaluation can
    // skip the write to local64, even when it occurs inside a call argument.
    let arguments = vec![
        JavaExpr::Conditional {
            condition: Box::new(condition()),
            when_true: Box::new(store(127)),
            when_false: Box::new(store(127)),
        },
        JavaExpr::Binary {
            left: Box::new(condition()),
            op: JavaBinaryOp::LogicalOr,
            right: Box::new(store(64)),
        },
    ];
    statements.push(JavaStmt::Expression(JavaExpr::Call {
        receiver: None,
        owner: None,
        virtual_target: None,
        type_arguments: Vec::new(),
        method: JavaIdentifier::from_hint("observe"),
        args: arguments,
    }));
    statements.push(JavaStmt::Return(Some(JavaExpr::NewArray {
        element_type: JavaType::boolean(),
        dimensions: Vec::new(),
        initializer: (0..names.len()).map(name).collect(),
    })));
    let mut body = JavaMethodBody {
        root: JavaStmt::Block(statements),
    };
    assert!(DefiniteAssignment.apply(&mut body).unwrap());
    let JavaStmt::Block(statements) = &body.root else {
        panic!("method block must be preserved");
    };
    for (index, statement) in statements[..names.len()].iter().enumerate() {
        let JavaStmt::Variable { name, value, .. } = statement else {
            panic!("missing declaration for local{index}");
        };
        assert_eq!(name, &names[index]);
        let definitely_assigned = index % 3 == 0 || index == 127;
        let initializer =
            (!definitely_assigned).then_some(JavaExpr::Literal(JavaLiteral::Boolean(false)));
        assert_eq!(*value, initializer, "local{index}");
    }
}
