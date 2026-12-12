//! Standalone presentation of the exact trace document. No APK bytes,
//! file paths or recovered names are interpolated into executable code.
use super::{Document, Failure};
use std::io::{self, Write};

const TEMPLATE: &str = include_str!("report.html");

pub(super) fn write(writer: &mut dyn Write, document: &Document) -> Result<(), Failure> {
    let (before, after) = TEMPLATE.split_once("<!--TRACE-->").ok_or_else(|| Failure {
        code: 1,
        message: "missing trace document slot".into(),
    })?;
    writer
        .write_all(before.as_bytes())
        .map_err(Failure::output)?;
    serde_json::to_writer(ScriptData(writer), document).map_err(|error| Failure {
        code: 1,
        message: error.to_string(),
    })?;
    writer.write_all(after.as_bytes()).map_err(Failure::output)
}

/// A script data block ends at a literal HTML end tag, even inside a JSON
/// string. Escape every less-than byte as it is written, including across
/// serializer write boundaries. JSON.parse restores the original text.
struct ScriptData<'a>(&'a mut dyn Write);

impl Write for ScriptData<'_> {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        let mut start = 0;
        for (index, &byte) in input.iter().enumerate() {
            if byte == b'<' {
                self.0.write_all(&input[start..index])?;
                self.0.write_all(br"\u003c")?;
                start = index + 1;
            }
        }
        self.0.write_all(&input[start..])?;
        Ok(input.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_never_exits_the_script_element_and_round_trips_exactly() {
        let text = "</ScRiPt><script>const injected = 1</script><!--<>&\u{2028}π";
        let input = serde_json::to_vec(text).unwrap();
        let mut bytes = Vec::new();
        let mut writer = ScriptData(&mut bytes);
        for byte in input {
            writer.write_all(&[byte]).unwrap();
        }
        assert!(!bytes.contains(&b'<'));
        assert_eq!(serde_json::from_slice::<String>(&bytes).unwrap(), text);
    }
}
