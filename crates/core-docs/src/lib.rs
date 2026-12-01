use pulldown_cmark::{html, Options, Parser};
use renva_core_archive::{create_zip, extract_zip, ArchiveFileInput};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

const MAX_OFFICE_XML_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataFormat {
    Json,
    Yaml,
    Toml,
    Xml,
    Csv,
    Tsv,
    Ini,
    Env,
    Ndjson,
}

pub fn parse_data_format(name: &str) -> Result<DataFormat, String> {
    match name.to_ascii_lowercase().as_str() {
        "json" => Ok(DataFormat::Json),
        "yaml" | "yml" => Ok(DataFormat::Yaml),
        "toml" => Ok(DataFormat::Toml),
        "xml" => Ok(DataFormat::Xml),
        "csv" => Ok(DataFormat::Csv),
        "tsv" => Ok(DataFormat::Tsv),
        "ini" | "cfg" => Ok(DataFormat::Ini),
        "env" => Ok(DataFormat::Env),
        "jsonl" | "ndjson" => Ok(DataFormat::Ndjson),
        other => Err(format!("Unsupported data format: {other}")),
    }
}

fn parse_delimited_to_json(input: &str, delimiter: u8) -> Result<Value, String> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(input.as_bytes());
    let headers: Vec<String> = reader
        .headers()
        .map_err(|e| format!("Invalid table headers: {e}"))?
        .iter()
        .map(|h| h.to_string())
        .collect();
    let mut rows = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|e| format!("Invalid table row: {e}"))?;
        let mut map = Map::new();
        for (i, header) in headers.iter().enumerate() {
            map.insert(
                header.clone(),
                Value::String(record.get(i).unwrap_or("").to_string()),
            );
        }
        rows.push(Value::Object(map));
    }
    Ok(Value::Array(rows))
}

pub fn json_to_table(value: &Value) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let items: Vec<&Value> = match value {
        Value::Array(arr) => arr.iter().collect(),
        Value::Object(_) => vec![value],
        _ => return Err("Tabular export requires a JSON object or array of objects".into()),
    };
    let mut headers: Vec<String> = Vec::new();
    for item in &items {
        if let Some(obj) = item.as_object() {
            for key in obj.keys() {
                if !headers.contains(key) {
                    headers.push(key.clone());
                }
            }
        }
    }
    if headers.is_empty() {
        return Err("No object columns found for tabular export".into());
    }
    let mut rows = Vec::with_capacity(items.len());
    for item in items {
        let obj = item.as_object();
        let row: Vec<String> = headers
            .iter()
            .map(|h| match obj.and_then(|o| o.get(h)) {
                None | Some(Value::Null) => String::new(),
                Some(Value::String(s)) => s.clone(),
                Some(other) => other.to_string(),
            })
            .collect();
        rows.push(row);
    }
    Ok((headers, rows))
}

pub fn table_to_json(headers: &[String], rows: &[Vec<String>]) -> Value {
    let arr = rows
        .iter()
        .map(|row| {
            let mut map = Map::new();
            for (i, header) in headers.iter().enumerate() {
                let key = if header.trim().is_empty() {
                    format!("col_{}", i + 1)
                } else {
                    header.clone()
                };
                map.insert(key, Value::String(row.get(i).cloned().unwrap_or_default()));
            }
            Value::Object(map)
        })
        .collect();
    Value::Array(arr)
}

fn json_to_delimited(value: &Value, delimiter: u8) -> Result<String, String> {
    let (headers, rows) = json_to_table(value)?;
    let mut wtr = csv::WriterBuilder::new()
        .delimiter(delimiter)
        .from_writer(Vec::new());
    wtr.write_record(&headers)
        .map_err(|e| format!("Header write failed: {e}"))?;
    for row in &rows {
        wtr.write_record(row)
            .map_err(|e| format!("Row write failed: {e}"))?;
    }
    let bytes = wtr
        .into_inner()
        .map_err(|e| format!("Table finalize failed: {e}"))?;
    String::from_utf8(bytes).map_err(|e| format!("UTF-8 error: {e}"))
}

fn parse_ini_to_json(input: &str) -> Value {
    let mut root = Map::new();
    let mut current_section: Option<String> = None;

    for raw_line in input.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') && line.len() >= 2 {
            current_section = Some(line[1..line.len() - 1].trim().to_string());
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            let val = Value::String(v.trim().trim_matches('"').to_string());
            if let Some(sec) = &current_section {
                let entry = root
                    .entry(sec.clone())
                    .or_insert_with(|| Value::Object(Map::new()));
                if let Some(map) = entry.as_object_mut() {
                    map.insert(key, val);
                }
            } else {
                root.insert(key, val);
            }
        }
    }
    Value::Object(root)
}

fn json_to_ini(value: &Value) -> Result<String, String> {
    let obj = value
        .as_object()
        .ok_or("INI export requires a top-level object")?;
    let mut out = String::new();
    let mut sections = Vec::new();
    for (k, v) in obj {
        if let Some(sub) = v.as_object() {
            sections.push((k, sub));
        } else {
            out.push_str(&format!("{k}={}\n", scalar_to_string(v)));
        }
    }
    for (sec, sub) in sections {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!("[{sec}]\n"));
        for (k, v) in sub {
            out.push_str(&format!("{k}={}\n", scalar_to_string(v)));
        }
    }
    Ok(out)
}

fn parse_env_to_json(input: &str) -> Value {
    let mut map = Map::new();
    for raw_line in input.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cleaned = line.strip_prefix("export ").unwrap_or(line);
        if let Some((k, v)) = cleaned.split_once('=') {
            let key = k.trim().to_string();
            let raw_val = v.trim();
            let unquoted = if (raw_val.starts_with('"') && raw_val.ends_with('"'))
                || (raw_val.starts_with('\'') && raw_val.ends_with('\''))
            {
                &raw_val[1..raw_val.len().saturating_sub(1)]
            } else {
                raw_val
            };
            map.insert(key, Value::String(unquoted.to_string()));
        }
    }
    Value::Object(map)
}

fn flatten_env(prefix: &str, value: &Value, out: &mut String) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let next = if prefix.is_empty() {
                    k.to_ascii_uppercase()
                } else {
                    format!("{prefix}_{}", k.to_ascii_uppercase())
                };
                flatten_env(&next, v, out);
            }
        }
        other => {
            let raw = scalar_to_string(other);
            if raw.contains(' ') || raw.contains('#') || raw.contains('=') {
                let escaped = raw.replace('"', "\\\"");
                out.push_str(&format!("{prefix}=\"{escaped}\"\n"));
            } else {
                out.push_str(&format!("{prefix}={raw}\n"));
            }
        }
    }
}

fn json_to_env(value: &Value) -> Result<String, String> {
    if !value.is_object() {
        return Err(".env export requires a top-level object".into());
    }
    let mut out = String::new();
    flatten_env("", value, &mut out);
    Ok(out)
}

fn parse_ndjson_to_json(input: &str) -> Result<Value, String> {
    let mut rows = Vec::new();
    for (idx, line) in input.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let item: Value = serde_json::from_str(trimmed)
            .map_err(|e| format!("Invalid JSON on line {}: {e}", idx + 1))?;
        rows.push(item);
    }
    Ok(Value::Array(rows))
}

fn json_to_ndjson(value: &Value) -> Result<String, String> {
    let mut out = String::new();
    match value {
        Value::Array(arr) => {
            for item in arr {
                out.push_str(&serde_json::to_string(item).map_err(|e| e.to_string())?);
                out.push('\n');
            }
        }
        other => {
            out.push_str(&serde_json::to_string(other).map_err(|e| e.to_string())?);
            out.push('\n');
        }
    }
    Ok(out)
}

fn xml_node_to_json(node: roxmltree::Node<'_, '_>) -> Value {
    let mut map = Map::new();
    for attr in node.attributes() {
        map.insert(
            format!("@{}", attr.name()),
            Value::String(attr.value().to_string()),
        );
    }
    let element_children: Vec<_> = node.children().filter(|n| n.is_element()).collect();
    if element_children.is_empty() {
        let text = node.text().unwrap_or("").trim();
        if map.is_empty() {
            return Value::String(text.to_string());
        }
        if !text.is_empty() {
            map.insert("#text".into(), Value::String(text.to_string()));
        }
        return Value::Object(map);
    }

    for child in element_children {
        let name = child.tag_name().name().to_string();
        let val = xml_node_to_json(child);
        if let Some(existing) = map.get_mut(&name) {
            if let Value::Array(arr) = existing {
                arr.push(val);
            } else {
                let prev = existing.take();
                *existing = Value::Array(vec![prev, val]);
            }
        } else {
            map.insert(name, val);
        }
    }
    Value::Object(map)
}

fn parse_xml_to_json(input: &str) -> Result<Value, String> {
    let doc = roxmltree::Document::parse(input).map_err(|e| format!("Invalid XML: {e}"))?;
    let root = doc.root_element();
    let mut map = Map::new();
    map.insert(root.tag_name().name().to_string(), xml_node_to_json(root));
    Ok(Value::Object(map))
}

fn sanitize_xml_tag(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() || cleaned.as_bytes()[0].is_ascii_digit() {
        format!("item_{cleaned}")
    } else {
        cleaned
    }
}

fn write_json_as_xml(tag: &str, value: &Value, indent: usize, pretty: bool, out: &mut String) {
    let pad = if pretty {
        "  ".repeat(indent)
    } else {
        String::new()
    };
    let nl = if pretty { "\n" } else { "" };
    let safe_tag = sanitize_xml_tag(tag);

    match value {
        Value::Object(map) => {
            out.push_str(&format!("{pad}<{safe_tag}>{nl}"));
            for (k, v) in map {
                write_json_as_xml(k, v, indent + 1, pretty, out);
            }
            out.push_str(&format!("{pad}</{safe_tag}>{nl}"));
        }
        Value::Array(arr) => {
            for item in arr {
                write_json_as_xml(&safe_tag, item, indent, pretty, out);
            }
        }
        other => {
            let escaped = xml_escape(&scalar_to_string(other));
            out.push_str(&format!("{pad}<{safe_tag}>{escaped}</{safe_tag}>{nl}"));
        }
    }
}

fn json_to_xml(value: &Value, pretty: bool) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    match value {
        Value::Object(map) if map.len() == 1 => {
            let (k, v) = map.iter().next().unwrap();
            write_json_as_xml(k, v, 0, pretty, &mut out);
        }
        Value::Array(_) => {
            out.push_str("<root>\n");
            write_json_as_xml("item", value, 1, pretty, &mut out);
            out.push_str("</root>\n");
        }
        _ => write_json_as_xml("root", value, 0, pretty, &mut out),
    }
    out
}

fn scalar_to_string(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

pub fn parse_data_to_value(input: &str, from: DataFormat) -> Result<Value, String> {
    match from {
        DataFormat::Json => serde_json::from_str(input).map_err(|e| format!("Invalid JSON: {e}")),
        DataFormat::Yaml => {
            serde_yaml_ng::from_str(input).map_err(|e| format!("Invalid YAML: {e}"))
        }
        DataFormat::Toml => {
            let parsed: toml::Value =
                toml::from_str(input).map_err(|e| format!("Invalid TOML: {e}"))?;
            serde_json::to_value(parsed).map_err(|e| format!("TOML conversion error: {e}"))
        }
        DataFormat::Xml => parse_xml_to_json(input),
        DataFormat::Csv => parse_delimited_to_json(input, b','),
        DataFormat::Tsv => parse_delimited_to_json(input, b'\t'),
        DataFormat::Ini => Ok(parse_ini_to_json(input)),
        DataFormat::Env => Ok(parse_env_to_json(input)),
        DataFormat::Ndjson => parse_ndjson_to_json(input),
    }
}

pub fn format_value_to_data(value: &Value, to: DataFormat, pretty: bool) -> Result<String, String> {
    match to {
        DataFormat::Json => {
            if pretty {
                serde_json::to_string_pretty(value).map_err(|e| e.to_string())
            } else {
                serde_json::to_string(value).map_err(|e| e.to_string())
            }
        }
        DataFormat::Yaml => serde_yaml_ng::to_string(value).map_err(|e| e.to_string()),
        DataFormat::Toml => {
            if pretty {
                toml::to_string_pretty(value)
                    .map_err(|e| format!("TOML requires a top-level table/object: {e}"))
            } else {
                toml::to_string(value)
                    .map_err(|e| format!("TOML requires a top-level table/object: {e}"))
            }
        }
        DataFormat::Xml => Ok(json_to_xml(value, pretty)),
        DataFormat::Csv => json_to_delimited(value, b','),
        DataFormat::Tsv => json_to_delimited(value, b'\t'),
        DataFormat::Ini => json_to_ini(value),
        DataFormat::Env => json_to_env(value),
        DataFormat::Ndjson => json_to_ndjson(value),
    }
}

pub fn convert_data(
    input: &str,
    from: DataFormat,
    to: DataFormat,
    pretty: bool,
) -> Result<String, String> {
    let value = parse_data_to_value(input, from)?;
    format_value_to_data(&value, to, pretty)
}

pub fn table_to_markdown(headers: &[String], rows: &[Vec<String>]) -> String {
    if headers.is_empty() {
        return String::new();
    }
    let esc = |s: &str| s.replace('|', "\\|").replace('\n', " ");
    let mut out = String::new();
    out.push_str("| ");
    out.push_str(
        &headers
            .iter()
            .map(|h| esc(h))
            .collect::<Vec<_>>()
            .join(" | "),
    );
    out.push_str(" |\n| ");
    out.push_str(
        &headers
            .iter()
            .map(|_| "---")
            .collect::<Vec<_>>()
            .join(" | "),
    );
    out.push_str(" |\n");
    for row in rows {
        out.push_str("| ");
        let cells: Vec<String> = (0..headers.len())
            .map(|i| esc(row.get(i).map(String::as_str).unwrap_or("")))
            .collect();
        out.push_str(&cells.join(" | "));
        out.push_str(" |\n");
    }
    out
}

pub fn table_to_html(headers: &[String], rows: &[Vec<String>], title: &str) -> String {
    let safe_title = xml_escape(title);
    let mut body = String::from("<table><thead><tr>");
    for h in headers {
        body.push_str(&format!("<th>{}</th>", xml_escape(h)));
    }
    body.push_str("</tr></thead><tbody>");
    for row in rows {
        body.push_str("<tr>");
        for i in 0..headers.len() {
            let cell = row.get(i).map(String::as_str).unwrap_or("");
            body.push_str(&format!("<td>{}</td>", xml_escape(cell)));
        }
        body.push_str("</tr>");
    }
    body.push_str("</tbody></table>");
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>{safe_title}</title><style>body{{font-family:system-ui,sans-serif;padding:24px}}table{{border-collapse:collapse;width:100%}}th,td{{border:1px solid #ccc;padding:6px 10px;text-align:left}}th{{background:#f4f4f4}}</style></head><body>{body}</body></html>\n"
    )
}

pub fn markdown_to_html(input: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(input, options);
    let mut out = String::new();
    html::push_html(&mut out, parser);
    out
}

pub fn wrap_html_document(fragment: &str, title: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head><meta charset=\"utf-8\"><title>{}</title><style>body{{font-family:system-ui,sans-serif;max-width:780px;margin:2rem auto;padding:0 1rem;line-height:1.6}}pre,code{{background:#f4f4f5;padding:2px 6px;border-radius:4px}}</style></head>\n<body>\n{fragment}\n</body>\n</html>\n",
        xml_escape(title)
    )
}

pub fn html_to_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    let mut skip_block = false;
    let mut tag_buf = String::new();

    for ch in input.chars() {
        match ch {
            '<' => {
                in_tag = true;
                tag_buf.clear();
            }
            '>' if in_tag => {
                in_tag = false;
                let tag = tag_buf
                    .trim()
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if tag == "script" || tag == "style" {
                    skip_block = true;
                } else if tag == "/script" || tag == "/style" {
                    skip_block = false;
                } else if matches!(
                    tag.as_str(),
                    "br" | "br/" | "/p" | "/div" | "/li" | "/tr" | "/h1" | "/h2" | "/h3" | "/h4"
                ) {
                    out.push('\n');
                }
            }
            _ if in_tag => tag_buf.push(ch),
            _ if !skip_block => out.push(ch),
            _ => {}
        }
    }
    decode_basic_entities(&out)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn decode_basic_entities(input: &str) -> String {
    input
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

pub fn text_to_rtf(text: &str) -> Vec<u8> {
    let mut out = String::from("{\\rtf1\\ansi\\deff0\n{\\fonttbl{\\f0 Helvetica;}}\n\\f0\\fs22\n");
    for line in text.lines() {
        for ch in line.chars() {
            match ch {
                '\\' => out.push_str("\\\\"),
                '{' => out.push_str("\\{"),
                '}' => out.push_str("\\}"),
                c if c.is_ascii() => out.push(c),
                c => out.push_str(&format!("\\u{}?", c as i32)),
            }
        }
        out.push_str("\\par\n");
    }
    out.push('}');
    out.into_bytes()
}

pub fn rtf_to_text(input: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0usize;
    let mut group_depth = 0usize;
    let mut skip_group_depth: Option<usize> = None;

    while i < chars.len() {
        match chars[i] {
            '{' => {
                group_depth += 1;
                i += 1;
            }
            '}' => {
                if skip_group_depth == Some(group_depth) {
                    skip_group_depth = None;
                }
                group_depth = group_depth.saturating_sub(1);
                i += 1;
            }
            '\\' => {
                i += 1;
                if i >= chars.len() {
                    break;
                }
                let next = chars[i];
                if next == '\\' || next == '{' || next == '}' {
                    if skip_group_depth.is_none() {
                        out.push(next);
                    }
                    i += 1;
                } else if next == '\'' && i + 2 < chars.len() {
                    let hex: String = chars[i + 1..i + 3].iter().collect();
                    if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                        if skip_group_depth.is_none() {
                            out.push(byte as char);
                        }
                    }
                    i += 3;
                } else if next == '*' {
                    skip_group_depth = Some(group_depth);
                    i += 1;
                } else {
                    let start = i;
                    while i < chars.len() && chars[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let word: String = chars[start..i].iter().collect();
                    if i < chars.len() && (chars[i] == '-' || chars[i].is_ascii_digit()) {
                        i += 1;
                        while i < chars.len() && chars[i].is_ascii_digit() {
                            i += 1;
                        }
                    }
                    if i < chars.len() && chars[i] == ' ' {
                        i += 1;
                    }
                    if matches!(
                        word.as_str(),
                        "fonttbl" | "colortbl" | "stylesheet" | "info"
                    ) {
                        skip_group_depth = Some(group_depth);
                    } else if skip_group_depth.is_none() {
                        if word == "par" || word == "line" {
                            out.push('\n');
                        } else if word == "tab" {
                            out.push('\t');
                        }
                    }
                }
            }
            '\r' | '\n' => i += 1,
            ch => {
                if skip_group_depth.is_none() {
                    out.push(ch);
                }
                i += 1;
            }
        }
    }
    out.trim().to_string()
}

pub fn extract_docx_text(bytes: &[u8]) -> Result<String, String> {
    let entries = extract_zip(bytes, MAX_OFFICE_XML_BYTES)?;
    let doc_entry = entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case("word/document.xml"))
        .ok_or("Not a valid DOCX file: missing word/document.xml")?;
    let xml =
        std::str::from_utf8(&doc_entry.bytes).map_err(|e| format!("DOCX XML UTF-8 error: {e}"))?;
    let doc = roxmltree::Document::parse(xml).map_err(|e| format!("DOCX XML parse error: {e}"))?;

    let mut paragraphs = Vec::new();
    for node in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "p")
    {
        let mut line = String::new();
        for child in node.descendants() {
            if child.is_element() && child.tag_name().name() == "t" {
                if let Some(t) = child.text() {
                    line.push_str(t);
                }
            } else if child.is_element() && child.tag_name().name() == "tab" {
                line.push('\t');
            }
        }
        if !line.trim().is_empty() {
            paragraphs.push(line);
        }
    }
    Ok(paragraphs.join("\n\n"))
}

pub fn extract_pptx_text(bytes: &[u8]) -> Result<String, String> {
    let entries = extract_zip(bytes, MAX_OFFICE_XML_BYTES)?;
    let mut slides: Vec<&ArchiveFileInput> = entries
        .iter()
        .filter(|e| e.name.starts_with("ppt/slides/slide") && e.name.ends_with(".xml"))
        .collect();
    slides.sort_by(|a, b| a.name.cmp(&b.name));
    if slides.is_empty() {
        return Err("Not a valid PPTX file: no slides found".into());
    }
    let mut out = Vec::new();
    for (idx, slide) in slides.iter().enumerate() {
        let xml = std::str::from_utf8(&slide.bytes)
            .map_err(|e| format!("PPTX slide UTF-8 error: {e}"))?;
        let doc = roxmltree::Document::parse(xml).map_err(|e| format!("PPTX XML error: {e}"))?;
        let mut lines = Vec::new();
        for node in doc
            .descendants()
            .filter(|n| n.is_element() && n.tag_name().name() == "t")
        {
            if let Some(t) = node.text() {
                if !t.trim().is_empty() {
                    lines.push(t.trim().to_string());
                }
            }
        }
        if !lines.is_empty() {
            out.push(format!("## Slide {}\n\n{}", idx + 1, lines.join("\n")));
        }
    }
    Ok(out.join("\n\n"))
}

pub fn extract_odt_text(bytes: &[u8]) -> Result<String, String> {
    let entries = extract_zip(bytes, MAX_OFFICE_XML_BYTES)?;
    let content = entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case("content.xml"))
        .ok_or("Not a valid ODT file: missing content.xml")?;
    let xml = std::str::from_utf8(&content.bytes).map_err(|e| format!("ODT UTF-8 error: {e}"))?;
    let doc = roxmltree::Document::parse(xml).map_err(|e| format!("ODT XML error: {e}"))?;
    let mut paragraphs = Vec::new();
    for node in doc
        .descendants()
        .filter(|n| n.is_element() && matches!(n.tag_name().name(), "p" | "h"))
    {
        let text: String = node
            .descendants()
            .filter_map(|d| d.text())
            .collect::<String>();
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            if node.tag_name().name() == "h" {
                paragraphs.push(format!("## {trimmed}"));
            } else {
                paragraphs.push(trimmed.to_string());
            }
        }
    }
    Ok(paragraphs.join("\n\n"))
}

pub fn extract_epub_text(bytes: &[u8]) -> Result<String, String> {
    let entries = extract_zip(bytes, MAX_OFFICE_XML_BYTES)?;
    let mut chapters: Vec<&ArchiveFileInput> = entries
        .iter()
        .filter(|e| {
            let lower = e.name.to_ascii_lowercase();
            lower.ends_with(".xhtml") || lower.ends_with(".html") || lower.ends_with(".htm")
        })
        .collect();
    chapters.sort_by(|a, b| a.name.cmp(&b.name));
    if chapters.is_empty() {
        return Err("No HTML/XHTML chapters found inside EPUB".into());
    }
    let mut parts = Vec::new();
    for ch in chapters {
        if let Ok(html_str) = std::str::from_utf8(&ch.bytes) {
            let plain = html_to_text(html_str);
            if !plain.trim().is_empty() {
                parts.push(plain);
            }
        }
    }
    Ok(parts.join("\n\n---\n\n"))
}

fn col_letters_to_index(cell_ref: &str) -> usize {
    let mut idx = 0usize;
    for ch in cell_ref.chars() {
        if ch.is_ascii_alphabetic() {
            idx = idx * 26 + ((ch.to_ascii_uppercase() as usize) - ('A' as usize) + 1);
        } else {
            break;
        }
    }
    idx.saturating_sub(1)
}

fn index_to_col_letters(mut idx: usize) -> String {
    let mut chars = Vec::new();
    loop {
        chars.push((b'A' + (idx % 26) as u8) as char);
        if idx < 26 {
            break;
        }
        idx = idx / 26 - 1;
    }
    chars.into_iter().rev().collect()
}

pub fn extract_xlsx_table(bytes: &[u8]) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let entries = extract_zip(bytes, MAX_OFFICE_XML_BYTES)?;
    let mut shared_strings = Vec::new();
    if let Some(ss) = entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case("xl/sharedStrings.xml"))
    {
        if let Ok(xml) = std::str::from_utf8(&ss.bytes) {
            if let Ok(doc) = roxmltree::Document::parse(xml) {
                for si in doc
                    .descendants()
                    .filter(|n| n.is_element() && n.tag_name().name() == "si")
                {
                    let val: String = si
                        .descendants()
                        .filter(|d| d.is_element() && d.tag_name().name() == "t")
                        .filter_map(|t| t.text())
                        .collect();
                    shared_strings.push(val);
                }
            }
        }
    }

    let sheet = entries
        .iter()
        .find(|e| e.name.starts_with("xl/worksheets/sheet") && e.name.ends_with(".xml"))
        .ok_or("Not a valid XLSX file: missing worksheet XML")?;
    let xml = std::str::from_utf8(&sheet.bytes).map_err(|e| format!("XLSX UTF-8 error: {e}"))?;
    let doc = roxmltree::Document::parse(xml).map_err(|e| format!("XLSX XML error: {e}"))?;

    let mut all_rows: Vec<Vec<String>> = Vec::new();
    let mut max_cols = 0usize;
    for row_node in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "row")
    {
        let mut row: Vec<String> = Vec::new();
        for cell in row_node
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "c")
        {
            let col_idx = cell
                .attribute("r")
                .map(col_letters_to_index)
                .unwrap_or(row.len());
            while row.len() <= col_idx {
                row.push(String::new());
            }
            let cell_type = cell.attribute("t").unwrap_or("");
            let value = if cell_type == "s" {
                cell.children()
                    .find(|n| n.is_element() && n.tag_name().name() == "v")
                    .and_then(|v| v.text())
                    .and_then(|s| s.parse::<usize>().ok())
                    .and_then(|i| shared_strings.get(i))
                    .cloned()
                    .unwrap_or_default()
            } else if cell_type == "inlineStr" {
                cell.descendants()
                    .filter(|n| n.is_element() && n.tag_name().name() == "t")
                    .filter_map(|t| t.text())
                    .collect()
            } else {
                cell.children()
                    .find(|n| n.is_element() && n.tag_name().name() == "v")
                    .and_then(|v| v.text())
                    .unwrap_or("")
                    .to_string()
            };
            row[col_idx] = value;
        }
        max_cols = max_cols.max(row.len());
        if row.iter().any(|c| !c.trim().is_empty()) {
            all_rows.push(row);
        }
    }

    if all_rows.is_empty() {
        return Err("XLSX worksheet contains no data rows".into());
    }
    for row in &mut all_rows {
        row.resize(max_cols, String::new());
    }
    let headers = all_rows.remove(0);
    Ok((headers, all_rows))
}

pub fn extract_ods_table(bytes: &[u8]) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let entries = extract_zip(bytes, MAX_OFFICE_XML_BYTES)?;
    let content = entries
        .iter()
        .find(|e| e.name.eq_ignore_ascii_case("content.xml"))
        .ok_or("Not a valid ODS file: missing content.xml")?;
    let xml = std::str::from_utf8(&content.bytes).map_err(|e| format!("ODS UTF-8 error: {e}"))?;
    let doc = roxmltree::Document::parse(xml).map_err(|e| format!("ODS XML error: {e}"))?;

    let mut all_rows: Vec<Vec<String>> = Vec::new();
    let mut max_cols = 0usize;
    for row_node in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "table-row")
    {
        let mut row = Vec::new();
        for cell in row_node
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "table-cell")
        {
            let repeat: usize = cell
                .attribute((
                    "urn:oasis:names:tc:opendocument:xmlns:table:1.0",
                    "number-columns-repeated",
                ))
                .and_then(|s| s.parse().ok())
                .unwrap_or(1)
                .min(64);
            let text: String = cell
                .descendants()
                .filter(|d| d.is_element() && d.tag_name().name() == "p")
                .filter_map(|p| p.text())
                .collect::<Vec<_>>()
                .join(" ");
            for _ in 0..repeat {
                row.push(text.clone());
            }
        }
        while row.last().is_some_and(|c| c.is_empty()) {
            row.pop();
        }
        if !row.is_empty() {
            max_cols = max_cols.max(row.len());
            all_rows.push(row);
        }
    }
    if all_rows.is_empty() {
        return Err("ODS spreadsheet contains no data rows".into());
    }
    for row in &mut all_rows {
        row.resize(max_cols, String::new());
    }
    let headers = all_rows.remove(0);
    Ok((headers, all_rows))
}

pub fn build_xlsx_from_table(headers: &[String], rows: &[Vec<String>]) -> Result<Vec<u8>, String> {
    let mut sheet_rows = String::new();
    let all_rows = std::iter::once(headers).chain(rows.iter().map(Vec::as_slice));
    for (r_idx, row) in all_rows.enumerate() {
        let r_num = r_idx + 1;
        sheet_rows.push_str(&format!("<row r=\"{r_num}\">"));
        for (c_idx, val) in row.iter().enumerate() {
            let cell_ref = format!("{}{}", index_to_col_letters(c_idx), r_num);
            if let Ok(num) = val.trim().parse::<f64>() {
                if num.is_finite() && !val.trim().is_empty() {
                    sheet_rows.push_str(&format!("<c r=\"{cell_ref}\"><v>{num}</v></c>"));
                    continue;
                }
            }
            sheet_rows.push_str(&format!(
                "<c r=\"{cell_ref}\" t=\"inlineStr\"><is><t>{}</t></is></c>",
                xml_escape(val)
            ));
        }
        sheet_rows.push_str("</row>");
    }

    let sheet_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetData>{sheet_rows}</sheetData>
</worksheet>"#
    );

    let workbook_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets>
</workbook>"#;

    let workbook_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#;

    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;

    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#;

    create_zip(
        &[
            ArchiveFileInput {
                name: "[Content_Types].xml".into(),
                bytes: content_types.as_bytes().to_vec(),
            },
            ArchiveFileInput {
                name: "_rels/.rels".into(),
                bytes: root_rels.as_bytes().to_vec(),
            },
            ArchiveFileInput {
                name: "xl/workbook.xml".into(),
                bytes: workbook_xml.as_bytes().to_vec(),
            },
            ArchiveFileInput {
                name: "xl/_rels/workbook.xml.rels".into(),
                bytes: workbook_rels.as_bytes().to_vec(),
            },
            ArchiveFileInput {
                name: "xl/worksheets/sheet1.xml".into(),
                bytes: sheet_xml.into_bytes(),
            },
        ],
        6,
    )
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

fn docx_paragraph_xml(text: &str, heading_level: Option<u8>) -> String {
    let escaped = xml_escape(text);
    match heading_level {
        Some(1) => format!(
            "<w:p><w:r><w:rPr><w:b/><w:sz w:val=\"32\"/></w:rPr><w:t xml:space=\"preserve\">{escaped}</w:t></w:r></w:p>"
        ),
        Some(2) => format!(
            "<w:p><w:r><w:rPr><w:b/><w:sz w:val=\"26\"/></w:rPr><w:t xml:space=\"preserve\">{escaped}</w:t></w:r></w:p>"
        ),
        Some(_) => format!(
            "<w:p><w:r><w:rPr><w:b/><w:sz w:val=\"22\"/></w:rPr><w:t xml:space=\"preserve\">{escaped}</w:t></w:r></w:p>"
        ),
        None => format!(
            "<w:p><w:r><w:t xml:space=\"preserve\">{escaped}</w:t></w:r></w:p>"
        ),
    }
}

/// Builds a valid OOXML `.docx` archive from structured text/Markdown pages.
pub fn build_docx_from_pages(pages: &[String], title: Option<&str>) -> Result<Vec<u8>, String> {
    let mut body = String::new();
    if let Some(t) = title.map(str::trim).filter(|s| !s.is_empty()) {
        body.push_str(&docx_paragraph_xml(t, Some(1)));
    }

    for (idx, page) in pages.iter().enumerate() {
        if idx > 0 {
            body.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");
        }
        for raw_line in page.lines() {
            let line = raw_line.trim_end();
            if line.trim().is_empty() {
                body.push_str("<w:p/>");
            } else if let Some(rest) = line.strip_prefix("# ") {
                body.push_str(&docx_paragraph_xml(rest.trim(), Some(1)));
            } else if let Some(rest) = line.strip_prefix("## ") {
                body.push_str(&docx_paragraph_xml(rest.trim(), Some(2)));
            } else if let Some(rest) = line.strip_prefix("### ") {
                body.push_str(&docx_paragraph_xml(rest.trim(), Some(3)));
            } else {
                body.push_str(&docx_paragraph_xml(line, None));
            }
        }
    }

    let document_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    {body}
    <w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440"/></w:sectPr>
  </w:body>
</w:document>"#
    );

    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#;

    let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;

    create_zip(
        &[
            ArchiveFileInput {
                name: "[Content_Types].xml".into(),
                bytes: content_types.as_bytes().to_vec(),
            },
            ArchiveFileInput {
                name: "_rels/.rels".into(),
                bytes: rels.as_bytes().to_vec(),
            },
            ArchiveFileInput {
                name: "word/document.xml".into(),
                bytes: document_xml.into_bytes(),
            },
        ],
        6,
    )
}

pub fn markdown_to_docx(markdown: &str, title: Option<&str>) -> Result<Vec<u8>, String> {
    build_docx_from_pages(&[markdown.to_string()], title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_extended_data_formats_including_xml_tsv_ini_env_ndjson() {
        let csv_in = "name,role\nAna,Dev\nLuis,QA\n";
        let tsv = convert_data(csv_in, DataFormat::Csv, DataFormat::Tsv, false).unwrap();
        assert!(tsv.contains("Ana\tDev"));

        let ndjson = convert_data(&tsv, DataFormat::Tsv, DataFormat::Ndjson, false).unwrap();
        assert_eq!(ndjson.lines().count(), 2);

        let xml = convert_data(&ndjson, DataFormat::Ndjson, DataFormat::Xml, true).unwrap();
        assert!(xml.contains("<name>Ana</name>"));

        let env = "APP_NAME=Renva\nPORT=1421\n";
        let ini = convert_data(env, DataFormat::Env, DataFormat::Ini, true).unwrap();
        assert!(ini.contains("APP_NAME=Renva"));
    }

    #[test]
    fn round_trips_docx_xlsx_and_rtf() {
        let docx = markdown_to_docx("# Hello Renva\n\nBody text & <xml>.", Some("Doc")).unwrap();
        let extracted = extract_docx_text(&docx).unwrap();
        assert!(extracted.contains("Hello Renva"));
        assert!(extracted.contains("Body text & <xml>."));

        let headers = vec!["Item".into(), "Price".into()];
        let rows = vec![vec!["Keyboard".into(), "99".into()]];
        let xlsx = build_xlsx_from_table(&headers, &rows).unwrap();
        let (h2, r2) = extract_xlsx_table(&xlsx).unwrap();
        assert_eq!(h2, headers);
        assert_eq!(r2[0][0], "Keyboard");
        assert_eq!(r2[0][1], "99");

        let rtf = text_to_rtf("Line 1\nLine 2");
        let plain = rtf_to_text(std::str::from_utf8(&rtf).unwrap());
        assert!(plain.contains("Line 1"));
        assert!(plain.contains("Line 2"));
    }
}
