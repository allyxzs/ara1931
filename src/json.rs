//! Minimal JSON parser/serializer (stdlib only, no external crates).
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(BTreeMap<String, Value>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self { Value::Obj(m) => m.get(key), _ => None }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { Value::Str(s) => Some(s), _ => None }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self { Value::Num(n) => Some(*n), _ => None }
    }
    pub fn as_arr(&self) -> Option<&Vec<Value>> {
        match self { Value::Arr(a) => Some(a), _ => None }
    }
    pub fn to_json(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", *n as i64) }
                else { format!("{:.1}", n) }
            }
            Value::Str(s) => format!("\"{}\"", escape(s)),
            Value::Arr(a) => format!("[{}]", a.iter().map(|v| v.to_json()).collect::<Vec<_>>().join(",")),
            Value::Obj(m) => format!("{{{}}}", m.iter()
                .map(|(k, v)| format!("\"{}\":{}", escape(k), v.to_json()))
                .collect::<Vec<_>>().join(",")),
        }
    }
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

pub fn parse(input: &str) -> Result<Value, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut pos = 0usize;
    let v = value(&chars, &mut pos)?;
    skip_ws(&chars, &mut pos);
    if pos != chars.len() { return Err("trailing characters in JSON".into()); }
    Ok(v)
}

fn skip_ws(c: &[char], p: &mut usize) {
    while *p < c.len() && c[*p].is_whitespace() { *p += 1; }
}

fn value(c: &[char], p: &mut usize) -> Result<Value, String> {
    skip_ws(c, p);
    match c.get(*p) {
        Some('{') => {
            *p += 1;
            let mut map = BTreeMap::new();
            skip_ws(c, p);
            if c.get(*p) == Some(&'}') { *p += 1; return Ok(Value::Obj(map)); }
            loop {
                let key = match value(c, p)? {
                    Value::Str(s) => s,
                    _ => return Err("object key must be string".into()),
                };
                skip_ws(c, p);
                if c.get(*p) != Some(&':') { return Err("expected ':' in object".into()); }
                *p += 1;
                let v = value(c, p)?;
                map.insert(key, v);
                skip_ws(c, p);
                match c.get(*p) {
                    Some(',') => *p += 1,
                    Some('}') => { *p += 1; return Ok(Value::Obj(map)); }
                    _ => return Err("expected ',' or '}' in object".into()),
                }
            }
        }
        Some('[') => {
            *p += 1;
            let mut arr = Vec::new();
            skip_ws(c, p);
            if c.get(*p) == Some(&']') { *p += 1; return Ok(Value::Arr(arr)); }
            loop {
                arr.push(value(c, p)?);
                skip_ws(c, p);
                match c.get(*p) {
                    Some(',') => *p += 1,
                    Some(']') => { *p += 1; return Ok(Value::Arr(arr)); }
                    _ => return Err("expected ',' or ']' in array".into()),
                }
            }
        }
        Some('"') => Ok(Value::Str(string(c, p)?)),
        Some('t') => literal(c, p, "true", Value::Bool(true)),
        Some('f') => literal(c, p, "false", Value::Bool(false)),
        Some('n') => literal(c, p, "null", Value::Null),
        Some(ch) if ch.is_ascii_digit() || *ch == '-' => number(c, p),
        _ => Err("unexpected character in JSON".into()),
    }
}

fn literal(c: &[char], p: &mut usize, word: &str, v: Value) -> Result<Value, String> {
    for ch in word.chars() {
        if c.get(*p) != Some(&ch) { return Err("invalid literal".into()); }
        *p += 1;
    }
    Ok(v)
}

fn number(c: &[char], p: &mut usize) -> Result<Value, String> {
    let start = *p;
    while *p < c.len() && (c[*p].is_ascii_digit() || matches!(c[*p], '-' | '+' | '.' | 'e' | 'E')) {
        *p += 1;
    }
    let s: String = c[start..*p].iter().collect();
    s.parse::<f64>().map(Value::Num).map_err(|_| "invalid number".to_string())
}

fn string(c: &[char], p: &mut usize) -> Result<String, String> {
    *p += 1;
    let mut out = String::new();
    loop {
        match c.get(*p) {
            None => return Err("unterminated string".into()),
            Some('"') => { *p += 1; return Ok(out); }
            Some('\\') => {
                *p += 1;
                match c.get(*p) {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('u') => {
                        let hex: String = c.get(*p + 1..*p + 5).ok_or("bad unicode escape")?.iter().collect();
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad unicode escape")?;
                        out.push(char::from_u32(code).ok_or("bad unicode codepoint")?);
                        *p += 4;
                    }
                    Some(ch) => out.push(*ch),
                    None => return Err("unterminated escape".into()),
                }
                *p += 1;
            }
            Some(ch) => { out.push(*ch); *p += 1; }
        }
    }
}
