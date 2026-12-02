mod bindings {
    wit_bindgen::generate!({
        world: "import-records-world",
        with: {
            "wasi:io/streams@0.2.6": ::wasi::io::streams,
            "wasi:io/error@0.2.6": ::wasi::io::error,
            "wasi:clocks/monotonic-clock@0.2.6": ::wasi::clocks::monotonic_clock,
            "wasi:io/poll@0.2.6": ::wasi::io::poll,
            "wasi:http/types@0.2.6": ::wasi::http::types,
            "wasi:http/outgoing-handler@0.2.6": ::wasi::http::outgoing_handler,
        },
        generate_all,
    });

    use crate::ImportRecords;
    export!(ImportRecords);
}

mod download;
mod format;
mod import;
mod mapping;
mod read;

use crate::bindings::betty_blocks_types::data_api::data_api::{HelperContext, request};
use crate::bindings::betty_blocks_types::types::types::{BettyModel, BettyValue};
use crate::bindings::exports::betty_blocks::import_records::import_records::{
    BettyPropertyPath, ColumnCheck as WitColumnCheck, Delimiter, FileType, Guest, ImportResult,
    JsonString,
};
use crate::import::{ColumnCheck, Options, Outcome, Params, UniqueProperty};

struct ImportRecords;

impl Guest for ImportRecords {
    #[allow(clippy::too_many_arguments)]
    fn import_records(
        helper_context: HelperContext,
        file: BettyValue,
        file_type: FileType,
        delimiter: Delimiter,
        model: BettyModel,
        import_mapping: JsonString,
        format_mapping: JsonString,
        default_mapping: JsonString,
        deduplicate: Option<bool>,
        unique_property: Option<Vec<BettyPropertyPath>>,
        update_mapping: JsonString,
        column_check: WitColumnCheck,
    ) -> Result<ImportResult, String> {
        let url = download::file_url(&file)?;
        let unique_path = unique_property.unwrap_or_default();
        let names: Vec<&str> = unique_path.iter().map(|p| p.name.as_str()).collect();
        import::check_unique_path(&names)?;
        let params = Params::new(Options {
            model: &model.name,
            import_mapping: &import_mapping,
            format_mapping: &format_mapping,
            default_mapping: &default_mapping,
            deduplicate: deduplicate.unwrap_or(false),
            unique_property: unique_path.first().map(|property| UniqueProperty {
                name: &property.name,
                kind: &property.kind,
            }),
            update_mapping: &update_mapping,
            column_check: match column_check {
                WitColumnCheck::Off => ColumnCheck::Off,
                WitColumnCheck::Required => ColumnCheck::Required,
                WitColumnCheck::Mapped => ColumnCheck::Mapped,
                WitColumnCheck::Exact => ColumnCheck::Exact,
            },
        })?;

        let table = {
            let bytes = download::download(&url)?;
            match file_type {
                FileType::Csv => read::read_csv(
                    &bytes,
                    match delimiter {
                        Delimiter::Auto => None,
                        Delimiter::Semicolon => Some(b';'),
                        Delimiter::Comma => Some(b','),
                        Delimiter::Pipe => Some(b'|'),
                        Delimiter::Tab => Some(b'\t'),
                    },
                )?,
                FileType::Excel => read::read_excel(bytes)?,
            }
        };

        let outcome = import::run(&table, &params, &mut |query, variables| {
            request(&helper_context, query, variables)
        })?;
        Ok(match outcome {
            Outcome::Imported(summary) => ImportResult {
                result: summary.text(),
                column_errors: String::new(),
            },
            Outcome::ColumnMismatch(message) => ImportResult {
                result: import::Summary::default().text(),
                column_errors: message,
            },
        })
    }
}
