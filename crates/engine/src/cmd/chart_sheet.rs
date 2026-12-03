//! A chart's data from a spreadsheet: `chart.readSheet` shows a workbook's cells (to pick a range from), and
//! `chart.fromSheet` turns a range of them into the selected chart's data. The range's first row names the series and
//! its first column the categories, the way a chart's own data sheet is laid out.

use serde_json::{Value, json};

use super::chart::has_chart;
use crate::{CmdError, CmdResult, CommandSpec, Session, p};

/// The most rows and columns `chart.readSheet` returns.
const SHOWN_ROWS: usize = 200;
const SHOWN_COLS: usize = 40;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("chart.readSheet", "Read Spreadsheet", "Chart Design › Data", |_, v| {
            let (sheets, sheet, rows) = read_grid(v)?;
            let shown: Vec<Vec<String>> = rows.iter().take(SHOWN_ROWS).map(|r| r.iter().take(SHOWN_COLS).cloned().collect()).collect();
            Ok(json!({"sheets": sheets, "sheet": sheet, "rows": shown, "totalRows": rows.len()}))
        })
        .params(r#"{"path"?: string, "data"?: base64, "sheet"?: string} (a CSV, TSV, xlsx, xls or ods file: its sheets and the first 200 rows × 40 columns of one, the first when no `sheet`)"#)
        .pure(),
        CommandSpec::new("chart.fromSheet", "Chart Data from Spreadsheet", "Chart Design › Data", |s, v| {
            let (_, _, rows) = read_grid(v)?;
            let range = match p::str(v, "range") {
                Some(r) => parse_range(r).ok_or_else(|| CmdError::Params(format!("`range` `{r}` isn't a range like B2:E8")))?,
                None => (0, 0, rows.len().saturating_sub(1), rows.iter().map(Vec::len).max().unwrap_or(1).saturating_sub(1)),
            };
            let data = chart_data(&rows, range)?;
            run(s, data)
        })
        .params(r#"{"path"?: string, "data"?: base64, "sheet"?: string, "range"?: "A1:D6"} (the range's first row names the series, its first column the categories; the selected chart takes the numbers, or a new column chart at the cursor when none is selected)"#),
    ]
}

/// Gives the selected chart `data`, or inserts a chart of it at the cursor when no chart is selected.
fn run(s: &mut Session, data: Value) -> CmdResult {
    if has_chart(s).is_none() { s.run("chart.editData", &json!({ "data": data })) } else { s.run("insert.chart", &json!({ "data": data })) }
}

/// The workbook's sheet names, the sheet read, and its rows.
fn read_grid(v: &Value) -> Result<(Vec<String>, Option<String>, Vec<Vec<String>>), CmdError> {
    let bytes = if let Some(d) = p::str(v, "data") {
        crate::cmd::insert::base64_decode(d.trim()).ok_or_else(|| CmdError::Params("`data` isn't valid base64".into()))?
    } else if let Some(path) = p::str(v, "path") {
        crate::io::read_file(path).map_err(CmdError::Failed)?
    } else {
        return Err(CmdError::Params("`path` or `data` required".into()));
    };
    if quill_formats::sheet::detect(&bytes).is_some() {
        use quill_formats::sheet::{Pick, read_rows};
        let pick = match p::str(v, "sheet") {
            Some(name) => Pick::Name(name),
            None => Pick::Index(0),
        };
        let (names, rows) = read_rows(&bytes, pick).map_err(CmdError::Failed)?;
        let chosen = match pick {
            Pick::Name(n) => names.iter().find(|s| s.eq_ignore_ascii_case(n.trim())).cloned(),
            Pick::Index(i) => names.get(i).cloned(),
        };
        return Ok((names, chosen, rows));
    }
    let text = crate::io::decode_text(&bytes);
    if text.trim_start().starts_with('<') {
        return Err(CmdError::Failed("this file isn't a spreadsheet; save it as .xlsx, .ods or .csv and pick it again".into()));
    }
    // Tab-separated text reads by its tabs, the rest as comma-separated.
    let rows = if text.lines().next().is_some_and(|l| l.contains('\t')) {
        text.lines().map(|l| l.split('\t').map(str::to_string).collect()).collect()
    } else {
        super::mailings::parse_csv(&text)
    };
    Ok((Vec::new(), None, rows))
}

/// `A1:D6` (either corner first, `$` allowed) as 0-based (first row, first column, last row, last column).
pub(crate) fn parse_range(r: &str) -> Option<(usize, usize, usize, usize)> {
    let cell = |c: &str| -> Option<(usize, usize)> {
        let c = c.trim().replace('$', "").to_ascii_uppercase();
        let letters: String = c.chars().take_while(char::is_ascii_alphabetic).collect();
        let digits = c.get(letters.len()..)?;
        if letters.is_empty() || letters.len() > 3 || digits.is_empty() {
            return None;
        }
        let col = letters.bytes().try_fold(0usize, |n, b| n.checked_mul(26)?.checked_add(usize::from(b - b'A') + 1))? - 1;
        let row = digits.parse::<usize>().ok()?.checked_sub(1)?;
        Some((row, col))
    };
    let (a, b) = r.split_once(':').unwrap_or((r, r));
    let ((r0, c0), (r1, c1)) = (cell(a)?, cell(b)?);
    Some((r0.min(r1), c0.min(c1), r0.max(r1), c0.max(c1)))
}

/// The chart data of `range` in `rows`: the first row names the series, the first column names the categories.
fn chart_data(rows: &[Vec<String>], (r0, c0, r1, c1): (usize, usize, usize, usize)) -> Result<Value, CmdError> {
    use quill_doc::chart::{MAX_POINTS, MAX_SERIES};
    if r1 <= r0 || c1 <= c0 {
        return Err(CmdError::Params("pick at least two rows and two columns: the names, then the numbers".into()));
    }
    let at = |r: usize, c: usize| rows.get(r).and_then(|row| row.get(c)).map_or("", |s| s.trim());
    let names: Vec<String> = (c0 + 1..=c1).map(|c| at(r0, c).to_string()).collect();
    let categories: Vec<String> = (r0 + 1..=r1).map(|r| at(r, c0).to_string()).collect();
    if names.len() > MAX_SERIES || categories.len() > MAX_POINTS {
        return Err(CmdError::Params(format!("a chart holds at most {MAX_SERIES} series and {MAX_POINTS} categories")));
    }
    let mut series = Vec::with_capacity(names.len());
    for (j, name) in names.iter().enumerate() {
        let mut values = Vec::with_capacity(categories.len());
        for (i, _) in categories.iter().enumerate() {
            let t = at(r0 + 1 + i, c0 + 1 + j).replace([',', '$', '%', ' '], "");
            values.push(if t.is_empty() { Value::Null } else { t.parse::<f64>().ok().filter(|v| v.is_finite()).map_or(Value::Null, |v| json!(v)) });
        }
        series.push(json!({"name": name, "values": values}));
    }
    if series.iter().all(|s| s["values"].as_array().is_some_and(|v| v.iter().all(Value::is_null))) {
        return Err(CmdError::Failed("there are no numbers in that range".into()));
    }
    Ok(json!({"categories": categories, "series": series}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_read_either_way_round() {
        assert_eq!(parse_range("B2:D5"), Some((1, 1, 4, 3)));
        assert_eq!(parse_range("$D$5:b2"), Some((1, 1, 4, 3)));
        assert_eq!(parse_range("AA10"), Some((9, 26, 9, 26)));
        assert_eq!(parse_range("2:B"), None);
    }

    /// A sheet's range becomes the chart's categories and series; text in a number cell is a gap.
    #[test]
    fn a_range_becomes_categories_and_series() {
        let rows: Vec<Vec<String>> = [["Month", "Sales", "Costs"], ["Jan", "10", "4"], ["Feb", "1,200", "n/a"]]
            .iter()
            .map(|r| r.iter().map(|s| s.to_string()).collect())
            .collect();
        let d = chart_data(&rows, (0, 0, 2, 2)).unwrap();
        assert_eq!(d["categories"], json!(["Jan", "Feb"]));
        assert_eq!(d["series"][0], json!({"name": "Sales", "values": [10.0, 1200.0]}));
        assert_eq!(d["series"][1]["values"], json!([4.0, null]));
        assert!(chart_data(&rows, (0, 0, 0, 2)).is_err(), "one row is only names");
    }

    /// With no chart selected, a range makes a new chart of it at the cursor.
    #[test]
    fn a_range_with_no_chart_selected_inserts_one() {
        let mut s = Session::new(quill_doc::Document::new());
        let csv = "Month,Sales\nJan,10\nFeb,12\n";
        let data = crate::cmd::insert::base64_encode(csv.as_bytes());
        s.run("chart.fromSheet", &json!({"data": data, "range": "A1:B3"})).unwrap();
        let json = serde_json::to_string(&s.doc.body).unwrap();
        assert!(json.contains("Sales") && json.contains("Feb"), "a chart of the range is in the document");
    }
}
