#[path = "support/native_api.rs"]
mod support;

#[test]
fn scalar_append_and_nested_snapshots_preserve_values_in_both_runtimes() {
    support::success(
        r#"
let leaves := [0, 1.5, true, null, "🙂", bytes([0, 255])]
mut result := []
let empty := result
for item in leaves { result = push(result, item) }
assert_equal(result, leaves)
assert_equal(empty, [])
let saved := result
mut nested := [result]
nested[0][5][0] = 65
assert_equal(saved, leaves)
assert_equal(result, leaves)
assert_equal(nested[0][5], bytes([65, 255]))
result = push(result, [leaves])
assert_equal(result[6][0], leaves)
assert_equal(saved, leaves)
"#,
    );
}

#[test]
fn shared_prefix_returns_do_not_pin_or_mutate_the_input() {
    support::success(
        r#"
func sample_shelf(shelf, i) {
    return [shelf,shelf[i][1]]
}
mut shelf := [[0,3],[1,5],[2,7]]
let original := sample_shelf(shelf, 1)
mut sum := 0
for i in [0, 1, 2, 1, 2, 0] {
    let pair := sample_shelf(shelf, i)
    sum += pair[1]
}
assert_equal(sum,30)
shelf[1][1] = [8]
assert_equal(original[0][1][1],5)
assert_equal(sample_shelf(shelf,1)[1],[8])
"#,
    );
}
