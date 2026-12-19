#[path = "support/native_api.rs"]
mod support;

#[test]
fn arithmetic_errors_unwind_nested_calls_and_preserve_caller_state() {
    for (operator, left, right) in [
        ("+", "9223372036854775807", "1"),
        ("-", "(-9223372036854775807 - 1)", "1"),
        ("*", "9223372036854775807", "2"),
        ("/", "8", "0"),
        ("%", "8", "0"),
        ("/", "(-9223372036854775807 - 1)", "-1"),
        ("%", "(-9223372036854775807 - 1)", "-1"),
        ("/", "8.0", "0.0"),
        ("%", "8.0", "0.0"),
    ] {
        support::success(&format!(
            r#"
            func calculate(a, b) {{ return a {operator} b }}
            func relay(a, b) {{ return 10 + calculate(a, b) }}
            mut completed := 0
            mut result := 42
            while completed < 3 {{
                mut caught := false
                try {{ result = relay({left}, {right}) }} except err {{ caught = true }}
                assert_equal(caught, true)
                assert_equal(result, 42)
                assert_equal(relay(6, 2), 10 + (6 {operator} 2))
                completed += 1
            }}
            assert_equal(completed, 3)
            "#
        ));
    }
}

#[test]
fn arithmetic_errors_reach_in_frame_and_outer_handlers() {
    support::success(
        r#"
        func negate(value) { return -value }
        func recover() {
            mut caught := false
            try { let value := 8 / 0 } except err { caught = true }
            assert_equal(caught, true)
            return 9
        }
        assert_equal(recover(), 9)
        mut caught := 0
        try {
            try { negate(-9223372036854775807 - 1) } except inner {
                caught += 1
                throw(inner)
            }
        } except outer { caught += 1 }
        assert_equal(caught, 2)
        assert_equal(negate(7), -7)
        func compound() {
            mut value := 9223372036854775807
            mut caught := false
            try { value += 1 } except err { caught = true }
            assert_equal(caught, true)
            assert_equal(value, 9223372036854775807)
        }
        compound()
        "#,
    );
}

#[test]
fn uncaught_arithmetic_errors_keep_diagnostics() {
    support::failure("func divide(a, b) { return a / b } divide(1, 0)", "Division by zero");
    support::failure(
        "func add(a, b) { return a + b } add(9223372036854775807, 1)",
        "Integer overflow",
    );
}

#[test]
fn discarded_local_updates_keep_overflow_and_readonly_checks() {
    support::success(
        r#"
        func check() {
            mut high := 9223372036854775807
            mut low := -9223372036854775807 - 1
            let fixed := 12
            mut caught := 0
            try { high += 1 } except err { caught += 1 }
            try { low -= 1 } except err { caught += 1 }
            try { fixed += 2 } except err { caught += 1 }
            assert_equal(caught, 3)
            assert_equal(high, 9223372036854775807)
            assert_equal(low, -9223372036854775807 - 1)
            assert_equal(fixed, 12)
            high -= 7
            low += 7
            assert_equal(high, 9223372036854775800)
            assert_equal(low, -9223372036854775801)
        }
        check()
        "#,
    );
}

#[test]
fn integer_branches_preserve_short_circuit_values_and_local_destinations() {
    support::success(
        r#"
        func step(start) {
            mut n := start
            mut other := 0
            mut hits := 0
            while n < 5 {
                other = n + 1
                if n == 2 { hits += 3 } else { hits -= 1 }
                n += 1
            }
            assert_equal(other, 5)
            assert_equal(n, 5)
            assert_equal(n < 5 && (1 / 0) == 0, false)
            assert_equal(n == 5 || (1 / 0) == 0, true)
            return hits
        }
        assert_equal(step(0), -1)
        assert_equal(step(2), 1)
        assert_equal(step(3), -2)
        "#,
    );
}
