use pulldown_cmark::{html, Options, Parser};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataFormat {
    Json,
    Yaml,
    Toml,
    Csv,
}

pub fn parse_data_format(name: &str) -> Result<DataFormat, String> {
    match name.to_ascii_lowercase().as_str() {
        "json" => Ok(DataFormat::Json),
        "yaml" | "yml" => Ok(DataFormat::Yaml),
        "toml" => Ok(DataFormat::Toml),
        "csv" => Ok(DataFormat::Csv),
        other => Err(format!("Unsupported data format: {other}")),
    }
}

fn parse_csv_to_json(input: &str) -> Result<Value, String> {
    let mut reader = csv::ReaderBuilder::new().from_reader(input.as_bytes());
    let headers: Vec<String> = reader
        .headers()
        .map_err(|e| format!("Invalid CSV headers: {e}"))?
        .iter()
        .map(|h| h.to_string())
        .collect();
    let mut rows = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|e| format!("Invalid CSV row: {e}"))?;
        let mut map = serde_json::Map::new();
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

fn json_to_csv(value: &Value) -> Result<String, String> {
    let arr = value
        .as_array()
        .ok_or("CSV export requires a JSON array of objects")?;
    let mut headers: Vec<String> = Vec::new();
    for item in arr {
        if let Some(obj) = item.as_object() {
            for key in obj.keys() {
                if !headers.contains(key) {
                    headers.push(key.clone());
                }
            }
        }
    }
    if headers.is_empty() {
        return Err("No object columns found to export as CSV".into());
    }
    let mut wtr = csv::Writer::from_writer(Vec::new());
    wtr.write_record(&headers)
        .map_err(|e| format!("CSV header write failed: {e}"))?;
    for item in arr {
        let obj = item.as_object();
        let row: Vec<String> = headers
            .iter()
            .map(|h| match obj.and_then(|o| o.get(h)) {
                None | Some(Value::Null) => String::new(),
                Some(Value::String(s)) => s.clone(),
                Some(other) => other.to_string(),
            })
            .collect();
        wtr.write_record(&row)
            .map_err(|e| format!("CSV row write failed: {e}"))?;
    }
    let bytes = wtr
        .into_inner()
        .map_err(|e| format!("CSV finalize failed: {e}"))?;
    String::from_utf8(bytes).map_err(|e| format!("CSV UTF-8 error: {e}"))
}

pub fn convert_data(
    input: &str,
    from: DataFormat,
    to: DataFormat,
    pretty: bool,
) -> Result<String, String> {
    let value: Value = match from {
        DataFormat::Json => {
            serde_json::from_str(input).map_err(|e| format!("Invalid JSON: {e}"))?
        }
        DataFormat::Yaml => {
            serde_yaml_ng::from_str(input).map_err(|e| format!("Invalid YAML: {e}"))?
        }
        DataFormat::Toml => {
            let parsed: toml::Value =
                toml::from_str(input).map_err(|e| format!("Invalid TOML: {e}"))?;
            serde_json::to_value(parsed).map_err(|e| format!("TOML conversion error: {e}"))?
        }
        DataFormat::Csv => parse_csv_to_json(input)?,
    };

    match to {
        DataFormat::Json => {
            if pretty {
                serde_json::to_string_pretty(&value).map_err(|e| e.to_string())
            } else {
                serde_json::to_string(&value).map_err(|e| e.to_string())
            }
        }
        DataFormat::Yaml => serde_yaml_ng::to_string(&value).map_err(|e| e.to_string()),
        DataFormat::Toml => {
            if pretty {
                toml::to_string_pretty(&value)
                    .map_err(|e| format!("TOML requires a top-level table/object: {e}"))
            } else {
                toml::to_string(&value)
                    .map_err(|e| format!("TOML requires a top-level table/object: {e}"))
            }
        }
        DataFormat::Csv => json_to_csv(&value),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_json_yaml_csv_and_markdown() {
        let csv_in = "name,role\nAna,Dev\nLuis,QA\n";
        let json = convert_data(csv_in, DataFormat::Csv, DataFormat::Json, true).unwrap();
        assert!(json.contains("\"Ana\""));

        let yaml = convert_data(&json, DataFormat::Json, DataFormat::Yaml, true).unwrap();
        assert!(yaml.contains("name: Ana"));

        let csv_out = convert_data(&yaml, DataFormat::Yaml, DataFormat::Csv, false).unwrap();
        assert!(csv_out.contains("Ana,Dev"));

        let html_out = markdown_to_html("# Renva\n\n- Local\n- Fast");
        assert!(html_out.contains("<h1>Renva</h1>"));
        assert!(html_out.contains("<li>Local</li>"));
    }
}
