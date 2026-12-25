"""Instrument disposable CI checkouts only. Never time an instrumented runner."""
from pathlib import Path


def inject(file, anchor, replacement):
    p = Path(file)
    text = p.read_text()
    if text.count(anchor) != 1:
        raise ValueError(anchor)
    p.write_text(text.replace(anchor, replacement))


# The disposable instrumented binary needs the existing test dependency.
meter = next(line for line in Path("Cargo.toml").read_text().splitlines()
             if line.startswith("alloc_count_global = "))
inject("Cargo.toml", meter, "")
inject("Cargo.toml", "[dependencies]\n", "[dependencies]\n" + meter + "\n")

main = "src/bin/kujo-light.rs"
light = "src/runtime_cli/light.rs"
inject(main, "fn main()", Path(__file__).with_name("count-alloc.rs").read_text() + "\nfn main()")
inject(main, "return code;", "report(); return code;")
inject(light, "    fuel: usize,", "    calls: usize, copies: usize, lines: usize, fuel: usize,")
inject(light, "fuel: 100_000_000,", "calls:0, copies:0, lines:0, fuel: 100_000_000,")
inject(light, "batch.run(&chunk, Vec::new(), 0)?;", '''batch.run(&chunk, Vec::new(), 0)?;
    eprintln!("vm {} {} {} {}", 100_000_000-batch.fuel, batch.calls, batch.copies, batch.lines);''')
inject(light, "Call(n) => {", "Call(n) => { self.calls+=1;")
inject(light, 'writeln!(self.output, "{n}")', 'self.lines+=1; writeln!(self.output, "{n}")')
# Count argument slots copied into a new frame. Register calls borrow their inputs.
p = Path(light)
text = p.read_text()
call = "self.run(f, stack.split_off(base), depth + 1)?"
if text.count(call) not in (1, 2):
    raise ValueError("changed call frame setup")
p.write_text(text.replace(call, "{ self.copies += *n; " + call + " }"))
