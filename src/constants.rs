// [FILENAME]: constants.rs

pub const MAX_CALL_DEPTH: usize = 256;

pub const EXIT_USAGE: i32 = 64; // bad CL args or incorrect usage
pub const EXIT_DATA: i32 = 65; // file I/O failure, scanner/parse error
pub const EXIT_RUNTIME: i32 = 70; // started, then failed partway
pub const INPUT_INDICATOR: &str = "> ";