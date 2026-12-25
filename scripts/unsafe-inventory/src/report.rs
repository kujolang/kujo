//! Human-readable companion to the token inventory. Include prose and checker
//! inputs containing the keyword, without charging them to executable code.
use serde_json::Value;
use std::{collections::BTreeMap, env, fmt::Write, fs};

#[derive(Default)]
pub struct Report {
    rows: String,
    csv: String,
    code: usize,
    prose: usize,
    unknown: usize,
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

impl Report {
    pub fn collect(&mut self, path: &str, text: &str, sites: &[Value]) {
        let mut lines = BTreeMap::new();
        for site in sites {
            self.unknown += usize::from(site[2] == "other_token");
            *lines.entry(site[0].as_u64().unwrap() as usize).or_insert(0) += 1;
        }
        let scope = match path {
            "src/jit.rs" => "jit",
            "src/vm.rs" => "vm",
            _ => path.split('/').next().unwrap(),
        };
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let count = lines.get(&number).copied().unwrap_or(0);
            let (kind, class) = if count > 0 {
                self.code += count;
                ("executable", format!("{scope}_executable"))
            } else if line.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "unsafe")
            {
                self.prose += 1;
                ("non_executable", format!("{scope}_comment_or_string"))
            } else {
                continue;
            };
            for _ in 0..count.max(1) {
                writeln!(
                    self.csv,
                    "{},{number},{},{},{}",
                    quote(path),
                    quote(kind),
                    quote(&class),
                    quote(line)
                )
                .unwrap();
                writeln!(
                    self.rows,
                    "| {} | {number} | {kind} | {class} | {} |",
                    path.replace('|', "\\|"),
                    line.replace('|', "\\|")
                )
                .unwrap();
            }
        }
    }

    pub fn save(self) -> Result<(), String> {
        let date = env::var("INVENTORY_DATE").map_err(|e| e.to_string())?;
        let summary = format!("# Unsafe Inventory\n\nGenerated: {date}\nCommand: bash scripts/generate_unsafe_inventory.sh\n\n## Summary\n\n- Total matches: {}\n- Executable matches: {}\n- Non-executable matches: {}\n- Unknown classifications: {}\n\nExecutable matches include declarations and attributes. See UNSAFE_INVENTORY.json for columns and construct kinds.\n\n## Rows\n\n| Path | Line | Kind | Classification | Text |\n| --- | ---: | --- | --- | --- |\n",self.code+self.prose,self.code,self.prose,self.unknown);
        fs::write(
            env::var_os("INVENTORY_MD").ok_or("missing Markdown path")?,
            summary + &self.rows,
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            env::var_os("INVENTORY_CSV").ok_or("missing CSV path")?,
            String::from("path,line,kind,classification,text\n") + &self.csv,
        )
        .map_err(|e| e.to_string())
    }
}
