//! Port of the v1 native function `jsonpath`:
//!
//! ```js
//! let parsed = data;
//! if (typeof data === 'string') parsed = JSON.parse(data);
//! const result = jsonpath.value(parsed, path);
//! return { [outputType]: result };
//! ```
//!
//! v1 uses the npm package `jsonpath` 1.1.1. This component uses `serde_json_path`
//! (RFC 9535). The common paths (`$.a.b`, `$.a[0]`, `$..a`, `$.a[*]`, `$['a b']`, slices and
//! filters such as `$.a[?(@.price > 10)]`) give the same result. These paths differ:
//!
//! - `$.a[-1]` selects the last element. v1 selects nothing.
//! - Script expressions such as `$.a[(@.length-1)]` and `$.a.length` are not supported.
//! - A member name that starts with a digit (`$.0`) needs the bracket notation (`$['0']`).

use serde_json::Value;
use serde_json_path::JsonPath;

use crate::exports::betty_blocks::jsonpath::jsonpath::{Guest, JsonpathOutput, OutputType};

wit_bindgen::generate!({ generate_all });

struct Jsonpath;

impl Guest for Jsonpath {
    fn jsonpath(
        data: String,
        path: String,
        output_type: OutputType,
    ) -> Result<JsonpathOutput, String> {
        let result = select(&data, &path)?.map(|value| value.to_string());

        Ok(to_output(output_type, result))
    }
}

export! {Jsonpath}

/// Returns the first value in `data` that `path` matches, as `jsonpath.value/2` of v1 does.
fn select(data: &str, path: &str) -> Result<Option<Value>, String> {
    let data = parse_data(data)?;
    let path = parse_path(path)?;

    Ok(path.query(&data).first().cloned())
}

/// The data is a JSON value. v1 parses a string value again as JSON, and then accepts only an
/// object or an array.
fn parse_data(data: &str) -> Result<Value, String> {
    let data = parse_json(data)?;
    let data = match data {
        Value::String(text) => parse_json(&text)?,
        other => other,
    };

    match data {
        Value::Object(_) | Value::Array(_) => Ok(data),
        _ => Err("The data needs to be an object or an array".to_string()),
    }
}

fn parse_json(json: &str) -> Result<Value, String> {
    serde_json::from_str(json).map_err(|error| format!("The data is not valid JSON: {error}"))
}

/// v1 also accepts a path without the root `$` (`store.book`) and reads it from the root.
fn parse_path(path: &str) -> Result<JsonPath, String> {
    let path = path.trim();
    if path.is_empty() {
        return Err("The JSONPath is empty".to_string());
    }

    let path = match path.starts_with('$') {
        true => path.to_string(),
        false => format!("$.{path}"),
    };

    JsonPath::parse(&path).map_err(|error| format!("The JSONPath is not valid: {error}"))
}

fn to_output(output_type: OutputType, result: Option<String>) -> JsonpathOutput {
    let empty = JsonpathOutput {
        text: None,
        number: None,
        boolean: None,
    };

    match output_type {
        OutputType::Text => JsonpathOutput {
            text: result,
            ..empty
        },
        OutputType::Number => JsonpathOutput {
            number: result,
            ..empty
        },
        OutputType::Boolean => JsonpathOutput {
            boolean: result,
            ..empty
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STORE: &str = r#"{
        "store": {
            "book": [
                {"title": "A", "price": 8, "available": true},
                {"title": "B", "price": 12, "available": false}
            ],
            "bicycle": {"color": "red", "price": 19.95}
        },
        "a b": 1
    }"#;

    fn select_json(data: &str, path: &str) -> Option<String> {
        select(data, path).unwrap().map(|value| value.to_string())
    }

    #[test]
    fn selects_a_member() {
        assert_eq!(
            select_json(STORE, "$.store.bicycle.color"),
            Some(r#""red""#.into())
        );
    }

    #[test]
    fn selects_an_array_element() {
        assert_eq!(
            select_json(STORE, "$.store.book[1].price"),
            Some("12".into())
        );
    }

    #[test]
    fn selects_the_first_match_of_many() {
        assert_eq!(select_json(STORE, "$..price"), Some("8".into()));
        assert_eq!(
            select_json(STORE, "$.store.book[*].title"),
            Some(r#""A""#.into())
        );
    }

    #[test]
    fn selects_with_a_filter() {
        assert_eq!(
            select_json(STORE, "$.store.book[?(@.price > 10)].title"),
            Some(r#""B""#.into())
        );
    }

    #[test]
    fn selects_with_the_bracket_notation() {
        assert_eq!(select_json(STORE, "$['a b']"), Some("1".into()));
    }

    #[test]
    fn selects_a_wildcard_in_the_key_order_of_the_data() {
        let books = r#"[{"title":"A","price":8,"available":true},{"title":"B","price":12,"available":false}]"#;

        assert_eq!(select_json(STORE, "$.store.*"), Some(books.into()));
    }

    #[test]
    fn selects_an_object() {
        assert_eq!(
            select_json(STORE, "$.store.bicycle"),
            Some(r#"{"color":"red","price":19.95}"#.into())
        );
    }

    #[test]
    fn selects_from_the_root_when_the_path_has_no_root() {
        assert_eq!(
            select_json(STORE, "store.book[0].title"),
            Some(r#""A""#.into())
        );
    }

    #[test]
    fn selects_nothing_when_the_path_does_not_match() {
        assert_eq!(select_json(STORE, "$.store.missing"), None);
    }

    #[test]
    fn selects_a_null_value() {
        assert_eq!(select_json(r#"{"a": null}"#, "$.a"), Some("null".into()));
    }

    #[test]
    fn parses_data_that_is_a_json_string() {
        let data = serde_json::to_string(r#"{"name": "John"}"#).unwrap();

        assert_eq!(select_json(&data, "$.name"), Some(r#""John""#.into()));
    }

    #[test]
    fn selects_from_an_array() {
        assert_eq!(select_json("[1, 2, 3]", "$[1]"), Some("2".into()));
    }

    #[test]
    fn rejects_data_that_is_not_an_object_or_an_array() {
        let error = "The data needs to be an object or an array".to_string();

        assert_eq!(select("5", "$"), Err(error.clone()));
        assert_eq!(select(r#""5""#, "$"), Err(error));
    }

    #[test]
    fn rejects_a_string_that_is_not_json() {
        let error = select(r#""not json""#, "$").unwrap_err();

        assert!(error.starts_with("The data is not valid JSON"), "{error}");
    }

    #[test]
    fn rejects_an_empty_path() {
        assert_eq!(select(STORE, " "), Err("The JSONPath is empty".to_string()));
    }

    #[test]
    fn rejects_an_invalid_path() {
        let error = select(STORE, "$.store[").unwrap_err();

        assert!(error.starts_with("The JSONPath is not valid"), "{error}");
    }

    #[test]
    fn sets_only_the_output_of_the_output_type() {
        let output = Jsonpath::jsonpath(
            STORE.into(),
            "$.store.book[0].available".into(),
            OutputType::Boolean,
        )
        .unwrap();

        assert_eq!(output.boolean, Some("true".into()));
        assert_eq!(output.text, None);
        assert_eq!(output.number, None);
    }

    #[test]
    fn sets_no_output_when_the_path_does_not_match() {
        let output =
            Jsonpath::jsonpath(STORE.into(), "$.missing".into(), OutputType::Text).unwrap();

        assert_eq!(output.text, None);
    }
}
