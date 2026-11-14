//! Generates the JSON Schema for `.linecop.yaml`.

use anyhow::Result;
use schemars::schema_for;

/// Generates a JSON Schema string for the linecop config format.
///
/// # Errors
/// Fails if the schema cannot be serialized to JSON.
pub fn generate() -> Result<String> {
    let schema = schema_for!(crate::config::Config);
    let json = serde_json::to_string_pretty(&schema)?;
    Ok(json)
}

#[cfg(test)]
mod tests {
    use super::generate;

    fn parsed() -> serde_json::Value {
        let output = generate().expect("generate");
        serde_json::from_str(&output).expect("valid json")
    }

    #[test]
    fn generates_valid_json() {
        assert!(parsed().is_object());
    }

    #[test]
    fn schema_has_version_and_default_properties() {
        let value = parsed();
        let props = value.get("properties").expect("properties");
        assert!(props.get("version").is_some());
        assert!(props.get("default").is_some());
    }

    #[test]
    fn schema_has_count_and_hidden_properties() {
        let value = parsed();
        let props = value.get("properties").expect("properties");
        assert!(props.get("count").is_some());
        assert!(props.get("hidden").is_some());
    }

    #[test]
    fn schema_has_restrictions_groups_rules_and_scopes() {
        let value = parsed();
        let props = value.get("properties").expect("properties");
        for name in ["restrictions", "groups", "rules", "scopes"] {
            assert!(props.get(name).is_some(), "{name} property");
        }
    }

    #[test]
    fn schema_has_no_old_properties() {
        let value = parsed();
        let props = value.get("properties").expect("properties");
        for name in ["limits", "overrides", "count_mode", "include_hidden"] {
            assert!(props.get(name).is_none(), "{name} is gone");
        }
    }

    #[test]
    fn default_accepts_false_a_line_count_or_a_cap_map() {
        let value = parsed();
        let variants = value
            .pointer("/properties/default/oneOf")
            .expect("default variants")
            .as_array()
            .expect("array");
        assert_eq!(variants.len(), 3, "false, a scalar, or a map");
    }

    #[test]
    fn a_cap_accepts_false_or_a_measured_value() {
        let value = parsed();
        let variants = value
            .pointer("/properties/default/oneOf/2/additionalProperties/oneOf")
            .expect("cap value variants")
            .as_array()
            .expect("array");
        assert_eq!(variants.len(), 2, "false or a cap");
    }

    #[test]
    fn select_names_the_built_in_scopes() {
        let value = parsed();
        let variants = value
            .pointer("/$defs/Select/oneOf")
            .expect("select variants")
            .as_array()
            .expect("array");
        let names: Vec<&str> = variants
            .iter()
            .filter_map(|variant| variant.get("const"))
            .filter_map(serde_json::Value::as_str)
            .collect();
        assert_eq!(names, ["comment-block", "comment-lines"]);
    }

    #[test]
    fn schema_pins_version_one() {
        let value = parsed();
        let version = value
            .pointer("/properties/version/const")
            .and_then(serde_json::Value::as_u64);
        assert_eq!(version, Some(1));
    }

    #[test]
    fn every_section_is_described() {
        let value = parsed();
        let props = value.get("properties").expect("properties");
        for name in [
            "version",
            "count",
            "default",
            "restrictions",
            "groups",
            "rules",
            "scopes",
            "root",
            "hidden",
        ] {
            let description = props
                .get(name)
                .and_then(|property| property.get("description"))
                .and_then(serde_json::Value::as_str);
            assert!(description.is_some_and(|text| !text.is_empty()), "{name}");
        }
    }

    #[test]
    fn schema_describes_false_caps_and_messages() {
        let value = parsed();
        let cap = value
            .pointer("/properties/default/oneOf/2/additionalProperties")
            .expect("cap value schema");
        let disabled = cap
            .pointer("/oneOf/0/const")
            .and_then(serde_json::Value::as_bool);
        assert_eq!(disabled, Some(false));
        let description = cap.get("description").and_then(serde_json::Value::as_str);
        assert!(description.is_some_and(|text| text.contains("false")));
        let message = value
            .pointer(
                "/properties/default/oneOf/2/additionalProperties/oneOf/1/oneOf/1/properties/message",
            )
            .expect("message property");
        assert!(message.get("description").is_some());
    }

    #[test]
    fn schema_describes_the_where_expression() {
        let value = parsed();
        let description = value
            .pointer("/$defs/Rule/properties/where/description")
            .and_then(serde_json::Value::as_str)
            .expect("where description");
        for part in ["group", "languages.", "&&", "||", "!"] {
            assert!(description.contains(part), "{part} in {description}");
        }
    }

    #[test]
    fn a_restriction_is_never_false() {
        let value = parsed();
        let variants = value
            .pointer("/properties/restrictions/oneOf")
            .and_then(serde_json::Value::as_array)
            .expect("restriction variants");
        assert_eq!(variants.len(), 2);
        assert!(
            variants
                .iter()
                .all(|variant| variant.get("const") != Some(&serde_json::Value::Bool(false)))
        );
    }

    #[test]
    fn committed_schema_is_in_sync() {
        let generated = generate().expect("generate");
        let committed =
            std::fs::read_to_string("linecop-schema.json").expect("read committed schema");
        assert_eq!(
            generated.trim(),
            committed.trim(),
            "linecop-schema.json is out of sync — run `just schema` to regenerate"
        );
    }
}
