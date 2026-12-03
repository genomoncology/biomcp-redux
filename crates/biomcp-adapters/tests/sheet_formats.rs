//! Format refusal at the public sheet reader.

use biomcp_adapters::sheet;
use biomcp_fetch::{Fetch, FetchConfig, Mode};
use biomcp_test_support::wait::machine_wait;
use biomcp_types::{FileKind, Reason};
use std::{io::Write, time::Duration};
use zip::{ZipWriter, write::SimpleFileOptions};

#[test]
fn xlsx_reader_refuses_ods_bytes() -> Result<(), Box<dyn std::error::Error>> {
    let mut ods = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    ods.start_file("mimetype", options)?;
    ods.write_all(b"application/vnd.oasis.opendocument.spreadsheet")?;
    ods.start_file("content.xml", options)?;
    ods.write_all(
        br#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
            office:version="1.3"><office:body><office:spreadsheet/></office:body></office:document-content>"#,
    )?;
    let bytes = ods.finish()?.into_inner();
    let directory = tempfile::tempdir()?;
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay {
            dir: directory.path().into(),
        },
        ..FetchConfig::default()
    })?;
    let deadline = fetch
        .deadline(machine_wait(Duration::from_secs(20)))
        .local();
    let reply = sheet::read(&bytes, FileKind::Xlsx, deadline);
    assert!(matches!(reply, Err(Reason::BadReply)), "{reply:?}");
    Ok(())
}
