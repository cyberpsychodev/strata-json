use serde_json::{json, Value};
use std::{collections::BTreeMap, io::Read};

pub fn read_data(reader: impl Read) -> Result<String, String> {
    let mut input = String::new();
    reader
        .take(LIMIT as u64 + 1)
        .read_to_string(&mut input)
        .map_err(|e| e.to_string())?;
    if input.len() > LIMIT {
        return Err("Input exceeds 5 MiB".into());
    }
    Ok(input)
}
pub fn load(path: &std::path::Path) -> Result<Value, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    profile(&read_data(file)?)
}
pub const LIMIT: usize = 5 * 1024 * 1024;
const TYPES: [&str; 6] = ["string", "number", "boolean", "array", "object", "null"];
fn parse(input: &str) -> Result<Vec<Value>, String> {
    if input.len() > LIMIT {
        return Err("Input exceeds 5 MiB".into());
    }
    let text = input.trim_start_matches('\u{feff}').trim();
    let rows = match serde_json::from_str(text) {
        Ok(Value::Array(v)) => v,
        Ok(v) => vec![v],
        Err(e) if text.lines().count() == 1 || text.starts_with('[') => return Err(e.to_string()),
        Err(_) => text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
            .map(|(i, l)| {
                serde_json::from_str(l).map_err(|e| format!("Record line {} — {e}", i + 1))
            })
            .collect::<Result<Vec<_>, _>>()?,
    };
    if rows.is_empty() {
        return Err("Provide at least one record".into());
    }
    Ok(rows)
}
pub fn profile(input: &str) -> Result<Value, String> {
    let rows = parse(input)?;
    let mut fields = BTreeMap::<&str, [usize; 6]>::new();
    for (i, row) in rows.iter().enumerate() {
        let obj = row
            .as_object()
            .ok_or_else(|| format!("Record {} must be an object", i + 1))?;
        for (k, v) in obj {
            let idx = match v {
                Value::String(_) => 0,
                Value::Number(_) => 1,
                Value::Bool(_) => 2,
                Value::Array(_) => 3,
                Value::Object(_) => 4,
                Value::Null => 5,
            };
            fields.entry(k).or_default()[idx] += 1;
            if fields.len() > 2000 {
                return Err("Maximum 2,000 distinct fields".into());
            }
        }
    }
    if fields.is_empty() {
        return Err("No fields found".into());
    }
    let mut data = Vec::with_capacity(fields.len());
    for (key, counts) in fields {
        let filled = counts[..5].iter().sum::<usize>();
        let types: Vec<_> = TYPES[..5]
            .iter()
            .zip(counts)
            .filter_map(|(kind, count)| (count > 0).then_some(kind))
            .collect();
        data.push(json!({
            "name": key, "types": types, "filled": filled,
            "nulls": counts[5], "missing": rows.len() - filled - counts[5]
        }));
    }
    Ok(json!({"records":rows.len(),"fields":data}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse() {
        let v = profile("{\"id\":1}\n{}\n{\"id\":null}\n{\"id\":\"x\"}").unwrap();
        assert_eq!(
            v["fields"][0],
            json!({"name":"id","filled":2,"nulls":1,"missing":1,"types":["string","number"]})
        );
    }
    #[test]
    fn nested() {
        assert_eq!(
            profile(r#"[{"a":[],"b":{},"c":false}]"#).unwrap()["fields"][1]["types"],
            json!(["object"])
        );
    }
    #[test]
    fn errors() {
        for x in ["", "[]", "{}", "[null]", "{", "{}\nbad"] {
            assert!(profile(x).is_err())
        }
    }
    #[test]
    fn limit() {
        assert!(profile(&" ".repeat(LIMIT + 1)).is_err())
    }
}
