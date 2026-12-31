use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use teigdeig_core::content::{FieldDef, FieldKind, STARTER_PACK, Schema};

/// A version of a schema in its fixed form. Every member of it, and of each
/// of its fields, is taken apart by name, so a member that the code gains
/// later does not compile here until it is written too.
fn fixed_form(schema: &Schema) -> String {
    let Schema {
        id,
        version,
        fields,
    } = *schema;
    let mut text = format!("schema: {id}\nversion: {version}\n");
    for field in fields {
        let FieldDef {
            name,
            kind,
            required,
        } = *field;
        let kind = match kind {
            FieldKind::Text {
                max_chars,
                multiline,
            } => format!("text, max_chars {max_chars}, multiline {multiline}"),
            FieldKind::Integer { min, max } => format!("integer, min {min}, max {max}"),
            FieldKind::Boolean => "boolean".to_owned(),
        };
        writeln!(text, "field: {name}, required {required}, {kind}").unwrap();
    }
    text
}

/// Both ways: a version in the code has its file and is as the file says,
/// and a file has its version in the code.
#[test]
fn every_version_of_a_schema_is_as_its_file_keeps_it() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas");
    let kept: BTreeMap<String, String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            (name, fs::read_to_string(entry.path()).unwrap())
        })
        .collect();
    let written: BTreeMap<String, String> = STARTER_PACK
        .iter()
        .map(|schema| {
            let name = format!("{}-{}.txt", schema.id, schema.version);
            (name, fixed_form(schema))
        })
        .collect();
    assert_eq!(written, kept);
}
