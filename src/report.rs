//! Equivalent to `app/pdf_report.py`. Takes already-loaded data from
//! `logic/storage`; never touches the database itself.

use crate::common::Device;
use std::path::{Path, PathBuf};

pub fn generate_pdf(history_dir: &Path, devices: &[Device]) -> PathBuf {
    let _ = devices;
    // TODO: build the document with printpdf (title, timestamp, table of
    // ip/hostname/vendor/os), mirroring app/pdf_report.py::generate_pdf.
    history_dir.join("report_TODO.pdf")
}
