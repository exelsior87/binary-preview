use std::fmt::Write;
use std::io::Read;

use csv::{ByteRecord, ReaderBuilder};

const PREVIEW_ROWS: usize = 10;
const PREVIEW_COLUMNS: usize = 9;

pub(super) fn format(reader: impl Read) -> csv::Result<String> {
    let mut reader = ReaderBuilder::new().flexible(true).from_reader(reader);
    let header = reader.byte_headers()?.clone();
    let mut column_count = header.len();
    let mut row_count = 0;
    let mut preview = Vec::new();
    let mut record = ByteRecord::new();

    while reader.read_byte_record(&mut record)? {
        column_count = column_count.max(record.len());
        row_count += 1;
        if preview.len() < PREVIEW_ROWS {
            preview.push(record.clone());
        }
    }

    let mut output = format!(
        "### CSV Preview\n\n**Rows:** {row_count} (excluding header) · **Columns:** {column_count}\n\n"
    );
    if column_count == 0 {
        output.push_str("_Empty CSV file._");
        return Ok(output);
    }

    let columns: Vec<Option<usize>> = if column_count <= PREVIEW_COLUMNS {
        (0..column_count).map(Some).collect()
    } else {
        let edge = PREVIEW_COLUMNS / 2;
        (0..edge)
            .map(Some)
            .chain(std::iter::once(None))
            .chain((column_count - edge..column_count).map(Some))
            .collect()
    };

    append_row(&mut output, &columns, |output, index| {
        match header.get(index) {
            Some(cell) if !cell.is_empty() => append_cell(output, cell),
            _ => {
                let _ = write!(output, "Column {}", index + 1);
            }
        }
    });

    for _ in &columns {
        output.push_str("| --- ");
    }
    output.push_str("|\n");

    for record in preview {
        append_row(&mut output, &columns, |output, index| {
            if let Some(cell) = record.get(index) {
                append_cell(output, cell);
            }
        });
    }

    if row_count > PREVIEW_ROWS {
        let _ = write!(output, "\nShowing first {PREVIEW_ROWS} rows.");
    }
    Ok(output)
}

fn append_row(
    output: &mut String,
    columns: &[Option<usize>],
    mut append_value: impl FnMut(&mut String, usize),
) {
    for column in columns {
        output.push_str("| ");
        match column {
            Some(index) => append_value(output, *index),
            None => output.push_str("..."),
        }
        output.push(' ');
    }
    output.push_str("|\n");
}

fn append_cell(output: &mut String, cell: &[u8]) {
    let cell = String::from_utf8_lossy(cell);
    let mut chars = cell.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' if chars.peek() == Some(&'\n') => {}
            '\r' | '\n' => output.push('↵'),
            '\t' => output.push(' '),
            ch if ch.is_ascii_punctuation() => {
                output.push('\\');
                output.push(ch);
            }
            ch => output.push(ch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_all_records_and_omits_middle_columns_and_later_rows() {
        let mut input = String::from("A,B,C,D,Skip1,Skip2,G,H,I,J\n");
        for index in 1..=12 {
            let _ = writeln!(input, "row{index},b,c,d,e,f,g,h,i,j");
        }

        let preview = format(input.as_bytes()).unwrap();
        assert!(preview.contains("**Rows:** 12 (excluding header) · **Columns:** 10"));
        assert!(preview.contains("| A | B | C | D | ... | G | H | I | J |"));
        assert!(preview.contains("| row10 | b | c | d | ... | g | h | i | j |"));
        assert!(!preview.contains("row11"));
        assert!(preview.ends_with("Showing first 10 rows."));
    }

    #[test]
    fn preserves_quoted_values_and_counts_columns_in_ragged_records() {
        let input = b"ID,Description\r\n0012,\"a,b | first\r\nsecond\"\r\n0013,\"a\"\"b\",extra";
        let preview = format(input.as_slice()).unwrap();

        assert!(preview.contains("**Rows:** 2 (excluding header) · **Columns:** 3"));
        assert!(preview.contains("| ID | Description | Column 3 |"));
        assert!(preview.contains("| 0012 | a\\,b \\| first↵second |  |"));
        assert!(preview.contains("| 0013 | a\\\"b | extra |"));
        assert!(!preview.contains("Showing first"));
    }
}
