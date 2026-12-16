use serde_json::{json, Value};
use std::{collections::BTreeMap, env, fs};
use tiny_http::{Header, Response, Server};

const LIMIT: usize = 5 * 1024 * 1024;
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
fn profile(input: &str) -> Result<Value, String> {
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
    let data:Vec<_>=fields.iter().map(|(key,c)|{
 let filled=c[..5].iter().sum::<usize>();
 let types:Vec<_>=TYPES[..5].iter().enumerate().filter(|(i,_)|c[*i]>0).map(|(_,t)|t).collect();
 json!({"name":key,"types":types,"filled":filled,"nulls":c[5],"missing":rows.len()-filled-c[5]})
 }).collect();
    Ok(json!({"records":rows.len(),"fields":data}))
}

fn main() -> Result<(), String> {
    if let Some(path) = env::args().nth(1) {
        let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
        println!(
            "{}",
            serde_json::to_string_pretty(&profile(&data)?).unwrap()
        );
        return Ok(());
    }
    let addr = "127.0.0.1:7341";
    let server = Server::http(addr).map_err(|e| e.to_string())?;
    println!("Strata • http://{addr}");
    for mut req in server.incoming_requests() {
        let host = req
            .headers()
            .iter()
            .find(|h| h.field.equiv("Host"))
            .map(|h| h.value.as_str());
        let (code, mime, body) = match (req.method().as_str(), req.url()) {
            _ if host != Some(addr) => (403, "text/plain", "Use 127.0.0.1:7341".into()),
            ("GET", "/") => (200, "text/html", include_str!("index.html").into()),
            ("POST", "/profile") if req.headers().iter().any(|h| h.field.equiv("X-Strata")) => {
                use std::io::Read;
                let mut s = String::new();
                match req
                    .as_reader()
                    .take(LIMIT as u64 + 1)
                    .read_to_string(&mut s)
                    .map_err(|_| "Expected UTF-8".to_string())
                    .and_then(|_| profile(&s))
                {
                    Ok(v) => (200, "application/json", v.to_string()),
                    Err(e) => (400, "application/json", json!({"error":e}).to_string()),
                }
            }
            _ => (404, "text/plain", "Not found".into()),
        };
        let _ = req.respond(
            Response::from_string(body)
                .with_status_code(code)
                .with_header(
                    Header::from_bytes("Content-Type", format!("{mime}; charset=utf-8")).unwrap(),
                ),
        );
    }
    Ok(())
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
