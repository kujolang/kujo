use std::fs;
use std::process::Command;

#[test]
fn text_transforms_keep_unicode_boundaries_and_value_semantics() {
    let root = tempfile::tempdir().unwrap();
    let script = root.path().join("text-transforms.kujo");
    fs::write(
        &script,
        r#"
let original := "café"
mut result := trim(original)
result += "!"
print(original)
print(result)
print(trim(" café "))
print(trim_start(" café ") == "café ")
print(trim_end(" café ") == " café")
print(pad_start("é", 3, "界x"))
print(pad_end("é", 3, ""))
print(pad_end("é", 0, "界"))
print(repeat("é", 1))
print(repeat("é", 0) == "")
print(repeat("é", 3))
print(replace("é🦀", "", "_"))
print(replace("é🦀", "é", "é"))
print(join(split("é🦀", ""), "|"))
print(join(["é"], "/"))
print(join(lines("first\r\nsecond\rthird\n\n"), "|") == "first|second\rthird|")
print(join(words(" one two\tthree "), "|"))
"#,
    )
    .unwrap();

    for interpreter in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.arg("run");
        if interpreter {
            command.arg("--interpreter");
        }
        let output = command.arg(&script).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            concat!(
                "café\ncafé!\ncafé\ntrue\ntrue\n",
                "界界é\né  \né\né\ntrue\nééé\n",
                "_é_🦀_\né🦀\n|é|🦀|\né\ntrue\none|two|three\n",
            )
        );
    }
}
