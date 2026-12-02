# Import records

This component downloads a CSV file or an Excel file. It converts the rows into records of a model.
It writes the records through the Data API:

- New records with `createMany<Model>`.
- Existing records with `upsertMany<Model>`, when `deduplicate` is true.

This component is a Rust port of the ActionsJS step `importCSV` 3.3.

## Options

| Option | Description |
|---|---|
| `file` | The file to import. Use a file property of a record (`{"name": ..., "url": ...}`) or the URL of a file as text. See "Download". |
| `file-type` | `csv` or `excel`. Excel reads the first sheet of an xlsx, xlsm, xls or ods file. |
| `delimiter` | The delimiter of a CSV file: `auto`, `semicolon`, `comma`, `pipe` or `tab`. See "CSV". |
| `model` | The model that gets the records. |
| `import-mapping` | The key is the name of a column in the file. The value is the database name of a property (`first_name`) or a belongs-to relation path (`company.name`). A key that ends with `*` is a required column. |
| `format-mapping` | The key is the name of a column. The value is a format. See "Formats". |
| `default-mapping` | The key is the database name of a property or a relation. The value goes into each new record and each updated record. |
| `deduplicate` | When true, a row with the value of an existing record in `unique-property` updates this record. The default is false. |
| `unique-property` | The property that identifies a record. Exactly one column of `import-mapping` must map to this property. A property of a relation fails the step. |
| `update-mapping` | The mapping for updated records, with the same rules as `import-mapping`. When this option is empty, the step uses `import-mapping`. |
| `column-check` | `off`, `required`, `mapped` or `exact`. The default is `off`. See "Column check". |

The step has two outputs:

- `result`: the number of created records and updated records, for example
  `Records created: 10, records updated: 2`. The text also gives the number of skipped rows, merged
  rows and relation values without a match.
- `column-errors`: empty when the file passes the column check. Otherwise a message for the user.

## Behaviour

### Order of work

The step converts all values before it writes a record. A value that does not agree with its
format fails the step. The message gives the row number and the name of the column, for example
`Row 14, column "Age": "twelve" is not a whole number`. The step also does the lookups for
relations and existing records before it writes a record.

The writes are not one transaction. The step sends 10,000 records in each request. It sends the new
records first and the updates after them. When a request fails, the message gives the rows and the
number of records that the step wrote before. These records stay in the database.

### Formats

- No format: a CSV value is text. An Excel cell keeps its type. An Excel date becomes `yyyy-MM-dd`,
  or `yyyy-MM-dd HH:mm:ss` when it has a time.
- `text`: the value as text. The Excel number `12` becomes `"12"`.
- `number`: a whole number. The step accepts `12.0` and `12,00`. The values `12.5`, `1.000`, `1,000`
  and `1e3` fail the step.
- `decimal` or `price`: a decimal number as text with a `.`. The step does not round the value.
  `12,5` becomes `12.5` and `12` becomes `12.00`. When a value has a `.` and a `,`, the last one is
  the decimal separator.
- `checkbox`: `true`, `false`, `1`, `0`, `yes`, `no`, `ja` or `nee`, in uppercase or lowercase.
- `Date, <pattern>`, `Time, <pattern>` or `Datetime, <pattern>`: the step reads the value with the
  pattern. It sends `yyyy-MM-dd`, `HH:mm:ss` or `yyyy-MM-dd HH:mm:ss`. `Date` with no pattern is
  `Date, dd-MM-yyyy`. The export notation `Date|dd-MM-yyyy` also works.

A pattern can use these letters:

- `y`. The year `yy` is from 1969 to 2068.
- `M`. `MMM` is `Jan` and `MMMM` is `January`, in English.
- `d`, `H`, `m`, `s` and `S`.
- `h` with `a` for AM and PM.

Text in single quotes stays as it is. A number can have fewer digits than the pattern. Thus
`dd-MM-yyyy` reads `1-2-2024`. A date column also accepts an ISO date such as `2024-01-31`. The step
uses an Excel date cell as it is. The step reads an Excel date number with the date system of the
workbook (1900 or 1904).

An empty cell, or a cell with only spaces, is `null`.

### Missing columns

The step does not set a property to `null` when its column is not in the file. When no column of
`import-mapping` is in the file, the step fails. The message gives the columns of the file. Usually
the cause is an incorrect delimiter or a typo. With the column check on, `column-errors` gives this
message.

### Relations

For a path such as `company.name`, the related model must have the name of the relation (`Company`).
The step finds the records with a `name` that is equal to a value in the file. It sets the relation
to the ID of the first record that it finds. The step removes the spaces around a text value
before it compares the value. A value with no match sets the relation to `{}`. The `result` output
gives the number of these values.

Give the column a `number` format or a `decimal` format when the related property is not text.

### Deduplication

The step finds the existing records with the values of the column for `unique-property`. The kind of
the property sets how the step compares the values:

- Integer, serial and the ID: whole numbers.
- Decimal and price: decimal numbers.
- Other kinds: text, without the spaces around it.

The step skips a row with an empty value in this column. The step merges rows with the same value.
Two rows for one existing record give one update. Two rows with one new value give one new record.
The values of the last row replace the values of the earlier rows.

A value in `default-mapping` also replaces this property in each updated record.

### CSV

- The step reads UTF-8, UTF-16 with a byte order mark, and Windows-1252. The step removes a byte
  order mark.
- A value in quotes can contain the delimiter, quotes (`""`) and line breaks.
- The step removes the spaces around a header name.
- The step skips a row with only empty values.
- The row number in a message is the line number in the file.

With `auto`, the step counts each delimiter in the header row and uses the most frequent one. When
two delimiters have the same count, the order is `,`, `;`, tab, `|`. When the header row has no
delimiter, the step uses `,`.

### Download

- The URL must start with `https://` or `http://`.
- The step encodes spaces and other characters that a URL cannot contain.
- A `#` or a `?` in a file name breaks the download, because a URL uses these characters.
- The step follows a maximum of 5 redirects.
- The maximum size of a file is 100 MB.
- The connection stops after 30 seconds. When a server connects but sends no data, only the time
  limit of the action stops the step.

### Requests

Each lookup page and each write is one request to the Data API. A lookup asks for 5000 values. When
the Data API refuses this request, the step asks again for 200 values. The step then uses 200 for
the remainder of the import.

## Column check

The column check examines the header row before the step converts a value or sends a request.

- `required`: the columns with a `*` key and the column for `unique-property`.
- `mapped`: all columns of `import-mapping`. When `deduplicate` is true, also all columns of
  `update-mapping`.
- `exact`: all mapped columns, each column one time, and no other columns.

When the file does not pass the check, the step does not import records and does not fail. The
`column-errors` output gives the missing columns and the columns that are not expected.

Add a Condition step after this step when the column check is on:

1. Make the Condition step examine if `column-errors` is empty.
2. On the branch for a value that is not empty, return `column-errors` to the user.

Without this Condition step, an action with an incorrect file ends normally and imports nothing.

The step compares column names exactly, with case and spaces in the name. It removes the spaces
around a name. A file can have a `*` in the header (`Email*` or `Email *`). An empty header is not an
unexpected column.

## Differences from the ActionsJS step

- The step has no batch options. A Wasm action can run for 10 minutes.
- The step has no logging option.
- An incorrect value fails the step. The ActionsJS step imported `null`, empty text or `true`.
- `column-check` replaces the option for required columns. A mismatch goes to an output.
- An error in the options fails the step before the download.
- The lookup for existing records uses a filter. The ActionsJS step read all records of the model.
- A missing column does not clear a property.
- `update-mapping` supports relations and formats.
- The step does not round decimal numbers.
- An empty CSV value is `null`, not empty text.
- `unique-property` is a property. Its kind sets the type of the comparison.
- The option names are kebab-case, for example `file`. Configure an old action again.

## Limits

The step keeps the file, the rows and the records in memory. A test without deduplication imported
50,000 rows in 12 seconds and 100,000 rows in 24 seconds.

## Known issues

- With debug logging on and a file property in `file`, the action can return an empty error with
  status 500. The import is complete. The cause is probably the debug logging of the platform.
- The tests did not examine a file input variable of an action as `file`. When this variable holds
  a reference and not a URL, the step cannot download the file.
- The tests did not examine Excel files on a canvas.

## Shared code

`parse_map`, `snake_to_camel` and `is_name` in `src/mapping.rs` are also in the `export-records`
step. Change all copies together.

## Build and test

```sh
just build
just test
```
