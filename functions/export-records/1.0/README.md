# Export records

This component exports the records of a model to a CSV file or an Excel (XLSX) file. It stores the
file through the `betty-blocks-types:upload-file@4.0.0` host interface. It returns the file reference.

This component is a Rust port of the ActionsJS step `export-to-csv` 3.4.

The step does not put the file reference in a record. Add a Create Record step or an Update Record
step after this step. Put the result in the property that you set in `property-target`.

## Options

| Option | Description |
|---|---|
| `file-type` | The type of the file: `csv` or `excel`. |
| `model-source` | The model with the records to export. |
| `filter` | A Data API filter without the outer braces, for example `type: { eq: "{{type}}" }`. An empty filter exports all records. |
| `filter-variables` | The values for the `{{name}}` tags in the filter. |
| `property-sort` | The property to sort on. Use a property with unique values. When this option is empty, the step sorts on `id`. |
| `sort-order` | `ASC` or `DESC`. |
| `delimiter` | The delimiter of a CSV file: `semicolon`, `comma`, `pipe`, `tab` or `space`. |
| `model-target` | The model that gets the file. The upload needs this model. |
| `property-target` | The file property that gets the file. The upload needs this property. |
| `file-name` | The name of the file without the extension. See "File name". |
| `export-property-mapping` | The columns. The key is the header of the column. The value is the database name of a property (`created_at`) or a path to a related property (`relation.property`). The columns have the order of the map. |
| `format-property-mapping` | The format of a column. The key is the header of the column. The value is `Date\|<pattern>`, `Datetime\|<pattern>`, `Time\|<pattern>`, `Decimal\|<separator>` or `Price\|<separator>`. |
| `use-bom` | Adds a byte order mark to a CSV file. The default is true. |
| `escape-formulas` | Puts a `'` in front of CSV text that a spreadsheet can run as a formula. The default is true. See "Formulas". |

## Behaviour

### Pages

The step asks the Data API for 5000 records in each request. It continues until it has `totalCount`
records. A short page does not stop the export, because the Data API can use a lower page limit.

The step always sorts the records. This prevents a record on two pages or on no page. The step fails
when a record is on two pages. The step also fails when a page is empty before it has `totalCount`
records. Thus the step does not store an incomplete file.

### CSV

- Each line ends with `\r\n`. The last line also ends with `\r\n`.
- Text is in double quotes. A `"` in the text becomes `""`.
- A yes/no value is `TRUE` or `FALSE`.
- A number has no quotes.
- An empty value is `""`.

### Excel

- The file has one sheet. The sheet has the name of `model-target`. The step removes characters that
  Excel does not accept and cuts the name to 31 characters.
- A number is a number cell. A yes/no value is a boolean cell. An empty value is an empty cell.
- An integer larger than 2^53 is text, because an Excel number cannot hold all its digits.
- A column with a `Date|`, `Datetime|` or `Time|` format contains Excel dates. A value stays text when
  Excel has no equal number format for the pattern, or when the date is before 1900-03-01.
- The header row is bold and frozen, and it has filter buttons.
- The width of a column fits its longest line, from 8 to 60 characters. A column with text on more
  than one line can have a width of 90 characters.
- A sheet holds a maximum of 1,048,575 records. The step fails when `totalCount` is larger.
- A cell holds a maximum of 32,767 characters. The step fails when a value is longer, and it gives
  the column and the record.

### Relations

A path such as `departments.description` on a has-many relation writes all values in one cell. Each
value is on a new line. The step does not write empty values. The step does not escape a value, so a
line break in a value looks like two values.

The step writes an object that is not a relation as JSON. A path with a character that is not a
letter, a digit or `_` fails the step.

### Filter variables

The step fills in the `{{name}}` tags with the same code as the `data-api-query` step.

- In quotes (`"{{name}}"`), a value can contain all text.
- Out of quotes (`{{name}}`), a value can only be a number, `true`, `false`, a name or a list of these
  values with commas. A name contains letters, digits, `_`, `-` and `.`.
- `{{{name}}}` puts the value in the filter with no check. Use it only for filter code from a trusted
  source.

The brackets of the filter must be balanced. Thus a value cannot close `where: { }` and add a field.

Example for a list of IDs:

```
id: { in: [{{ids}}] }
```

Give `ids` a value such as `1,2,3`, with no spaces.

### Dates

The patterns use the date-fns letters `y`, `M`, `d`, `E`, `Q`, `H`, `h`, `m`, `s`, `S` and `a`. Text in
single quotes stays as it is (`'at'`). Two single quotes (`''`) give one quote. The step formats a
datetime in UTC. Other letters fail the step, for example `YYYY` and `DD`. A value that is not a date,
a time or a datetime fails the step.

### File name

- The step adds `.csv` or `.xlsx`. A name that ends with this extension does not get it again.
- The step removes the spaces at the start and at the end of the name.
- The step keeps the spaces in the name.
- `/`, `\` and control characters become `_`.
- An empty name becomes `export`.

The `upload-file` host interface can change the name again. A test on 2026-11-28 gave
`Testcustomerchanged28-11-2026.xlsx` for the name `Test customer changed 28-11-2026`.

### Formulas

With `escape-formulas`, the step puts a `'` in front of CSV text that starts with `=`, `+`, `-`, `@`,
a tab or a carriage return. This prevents CSV injection. The `'` is part of the value. Set the option
to false for a file that a program reads, not a spreadsheet.

The step does not change a number with a sign, for example `-12,5`, `+31 6 1234 5678` and `-5%`. The
step also escapes the headers.

### Errors in the format mapping

The step fails before it gets records when the format mapping has an error:

- A key that is not a column of `export-property-mapping`.
- A value that is not text, or a value without `|`.
- An unknown kind, for example `Dates|`.
- An empty format.

The step ignores a row with no key and no value.

## Differences from the ActionsJS step

- No records give a file with only the header row. The ActionsJS step failed.
- The step formats datetimes in UTC. The ActionsJS step used the time zone of the server.
- `Datetime|` and `Time|` formats work. The ActionsJS step only used `Date|`.
- The step supports fewer date-fns letters. For example, `MMMM do, yyyy` fails.
- In `Date|dd|MM`, the pattern is `dd|MM`.
- An error in the format mapping fails the step. The ActionsJS step ignored it.
- An empty file name gives `export`. The ActionsJS step gave `undefined`.
- An empty value in Excel is an empty cell. The ActionsJS step wrote empty text.
- `Decimal|` and `Price|` only change numbers. The ActionsJS step also changed `v1.2-beta` to
  `v1,2-beta`.
- An incomplete export fails the step.
- A has-many relation gives one value on each line. The ActionsJS step wrote `[object Object]`.
- The option names are kebab-case, for example `model-source`. Configure an old action again.

## Limits

The step keeps the records, the file and the base64 text in memory. A very large export can use all
the memory. A test exported 200,000 records in 24 seconds. A test exported 50,000 records in 4.4
seconds.

## Shared code

`src/template.rs`, `src/graphql.rs` and `tests/templayed_cases.json` are copies from the
`data-api-request` step in the `wasm-blocks-store` repository. The value check in `src/filter.rs` is
a copy from its `data-api-query` step. Change all copies together.

## Build and test

```sh
just build
just test
```
