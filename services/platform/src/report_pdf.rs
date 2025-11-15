//! Minimal single-page PDF writer (no external PDF crate).

/// Escape PDF literal string (parentheses / backslash).
fn escape_pdf(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\\' => "\\\\".to_owned(),
            '(' => "\\(".to_owned(),
            ')' => "\\)".to_owned(),
            c if c.is_control() || (c as u32) > 127 => format!("\\{:03o}", (c as u32).min(255)),
            c => c.to_string(),
        })
        .collect()
}

/// Build a simple Helvetica one-page PDF from title + body lines.
pub fn build_simple_pdf(title: &str, lines: &[String]) -> Vec<u8> {
    let mut content = String::from("BT\n/F1 16 Tf\n50 750 Td\n");
    content.push_str(&format!("({}) Tj\n", escape_pdf(title)));
    content.push_str("/F1 10 Tf\n0 -28 Td\n");
    for (i, line) in lines.iter().take(48).enumerate() {
        if i > 0 {
            content.push_str("0 -14 Td\n");
        }
        let clipped: String = line.chars().take(90).collect();
        content.push_str(&format!("({}) Tj\n", escape_pdf(&clipped)));
    }
    content.push_str("ET\n");

    let stream = content;
    let stream_len = stream.len();

    let mut objects: Vec<String> = Vec::new();
    objects.push("<< /Type /Catalog /Pages 2 0 R >>".into());
    objects.push("<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into());
    objects.push(
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".into(),
    );
    objects.push(format!("<< /Length {stream_len} >>\nstream\n{stream}endstream"));
    objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into());

    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets: Vec<usize> = vec![0];
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.push_str(&format!("{} 0 obj\n{}\nendobj\n", i + 1, obj));
    }
    let xref_pos = pdf.len();
    pdf.push_str(&format!("xref\n0 {}\n", objects.len() + 1));
    pdf.push_str("0000000000 65535 f \n");
    for off in offsets.iter().skip(1) {
        pdf.push_str(&format!("{off:010} 00000 n \n"));
    }
    pdf.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
        objects.len() + 1
    ));
    pdf.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_header() {
        let bytes = build_simple_pdf("Bhishma", &["Line one".into(), "Line two".into()]);
        let s = String::from_utf8_lossy(&bytes);
        assert!(s.starts_with("%PDF-1.4"));
        assert!(s.contains("Bhishma"));
        assert!(s.contains("%%EOF"));
    }
}
