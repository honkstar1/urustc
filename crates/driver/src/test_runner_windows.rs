//! Windows has no fork or process groups, so the batch test protocol of
//! `test_runner.rs` is absent and each process runs its tool once.
use crate::compat::byte_string::StringError;
use crate::compat::output_stream::OutputStream;
use crate::compat::process::ProcessArguments;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;

pub type RealMain =
    fn(&Arguments<'_>, &mut StandardInput, &mut dyn OutputStream, &mut StandardError<'_>) -> i32;

pub fn main(
    argv: &ProcessArguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
    _clog_state: &mut u8,
    real_main: RealMain,
) -> Result<i32, StringError> {
    Ok(real_main(&argv.arguments, cin, cout, cerr))
}
