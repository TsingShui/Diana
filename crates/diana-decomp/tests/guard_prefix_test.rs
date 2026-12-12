mod support;

#[test]
fn guard_result_stays_before_both_operands_and_inside_its_original_protection() {
    let fixtures: [(&[u8], &str, bool); 2] = [
        (
            include_bytes!("../../../quality/fixtures/branches/guard-prefix/classes.dex"),
            "LGuardPrefix;",
            false,
        ),
        (
            include_bytes!("../../../quality/fixtures/branches/guard-prefix-catch/classes.dex"),
            "LGuardPrefixCatch;",
            true,
        ),
    ];
    for (bytes, owner, protected) in fixtures {
        let engine = support::engine(bytes);
        let class = support::class(bytes, &engine, owner);
        let method = engine
            .class_facts(class)
            .unwrap()
            .resolve_method(
                &"evaluate".encode_utf16().collect::<Vec<_>>(),
                &"(II)I".encode_utf16().collect::<Vec<_>>(),
            )
            .unwrap();
        let analysis = engine.analyze_method(class, method).unwrap();
        assert!(analysis.failures.is_empty(), "{:?}", analysis.failures);
        let text = analysis.rendered.text();
        let positions = [1, 2, 3].map(|tag| {
            let pattern = format!("mark({tag},");
            assert_eq!(text.matches(&pattern).count(), 1, "{text}");
            text.find(&pattern).unwrap()
        });
        assert!(
            positions[0] < positions[1] && positions[1] < positions[2],
            "{text}"
        );
        if protected {
            assert!(text.find("try {").expect(text) < positions[0], "{text}");
            let catch = text.find("catch (IllegalArgumentException ").expect(text);
            assert!(
                positions[2] < catch && catch < text.find("mark(4,").expect(text),
                "{text}"
            );
        }
    }
}
