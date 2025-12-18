use std::fs;
use std::path::Path;
use std::process;
use std::io;
use std::ptr;
use std::slice;
use std::fs::File;
use std::os::unix::io::AsRawFd;

use std::ffi::CString;
use prost::Message;
use clap::Parser;

#[derive(clap::ValueEnum, Debug, Clone)]
enum ProtocolArgs {
    Udp,
    Tcp,
    Both,
}

enum RecordTypesArgs {

}

enum SocketFamilyArgs {

}

// Read DNSTap files
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    // Path to dnstap log or direcetory containing dnstap files
    #[arg(short, long)]
    file: String,

    // Protocol
    #[arg(short, long, default_value = "both")]
    proto: ProtocolArgs,

    // Source
    #[arg(short, long)]
    source: Option<String>,

    // Since - Show entries not older than the specified date

    // Until - Show entries not newer than the specified date

    // Last

    // Follow

    
}

mod dnstap {
    include!(concat!(env!("OUT_DIR"), "/dnstap.rs"));
}
const SOCKET_PROTOCOL_UDP: i32 = 1;
const SOCKET_PROTOCOL_TCP: i32 = 2;

#[repr(C)]
pub struct fstrm_file_options { _unused: [u8;0] }
#[repr(C)]
pub struct fstrm_reader_options { _unused: [u8;0] }
#[repr(C)]
pub struct fstrm_reader { _unused: [u8;0] }
#[repr(C)]
pub struct fstrm_rdwr { _unused: [u8;0] }
pub type fstrm_res = u32;

pub const fstrm_res_fstrm_res_success: fstrm_res = 0;
pub const fstrm_res_fstrm_res_failure: fstrm_res = 1;
pub const fstrm_res_fstrm_res_again: fstrm_res = 2;
pub const fstrm_res_fstrm_res_invalid: fstrm_res = 3;
pub const fstrm_res_fstrm_res_stop: fstrm_res = 4;

unsafe extern "C" {
    pub fn fstrm_file_options_init() -> *mut fstrm_file_options;
    pub fn fstrm_file_options_set_file_path(
        opts: *mut fstrm_file_options, 
        path: *const std::os::raw::c_char
    );
    pub fn fstrm_reader_options_init() -> *mut fstrm_reader_options;
    pub fn fstrm_rdwr_init(fd: i32, flags: u32) -> *mut fstrm_rdwr;
    pub fn fstrm_file_reader_init(
        fopt: *mut fstrm_file_options, 
        ropt: *mut fstrm_reader_options
    ) -> *mut fstrm_reader;

    pub fn fstrm_reader_destroy(r: *mut *mut fstrm_reader) -> fstrm_res;
    pub fn fstrm_reader_read(r: *mut fstrm_reader, msg: *mut *mut u8, len: *mut usize) -> fstrm_res;
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let args = Args::parse();
    let path = Path::new(&args.file);

    // Check if file is a directory
    if path.is_dir() {

    }
    else if path.is_file() {
        unsafe {
            let cpath = CString::new(path.to_str().unwrap()).unwrap();

            let fstrm_file_options: *mut fstrm_file_options = fstrm_file_options_init();
            fstrm_file_options_set_file_path(fstrm_file_options, cpath.as_ptr());
            let mut reader: *mut fstrm_reader = fstrm_file_reader_init(fstrm_file_options, std::ptr::null_mut());

            loop {
                let mut buf: *mut u8 = std::ptr::null_mut();
                let mut len: usize = 0;
                let ret = fstrm_reader_read(reader, &mut buf, &mut len);

                if ret == fstrm_res_fstrm_res_success {
                    let slice = slice::from_raw_parts(buf, len);
                    match dnstap::Dnstap::decode(slice) {
                        Ok(msg) => {
                            //println!("{:?}", msg);
                            if let Some(inner) = &msg.message {
                                let skip = match args.proto {
                                    ProtocolArgs::Tcp => inner.socket_protocol != Some(SOCKET_PROTOCOL_TCP),
                                    ProtocolArgs::Udp => inner.socket_protocol != Some(SOCKET_PROTOCOL_UDP),
                                    ProtocolArgs::Both => false,
                                };
                                if skip {
                                    continue
                                }
                                println!("{:?}", msg);
                            }
                        }
                        Err(e) => {
                            eprintln!("Failed to decode message: {:?}", e);
                        }
                    }
                }
                else if ret == fstrm_res_fstrm_res_stop {
                    break; 
                    // TODO Clean up C objects
                }
            }
        }
    } 
    else {
        eprintln!("Path: {:?}, does not exists", path);
        std::process::exit(1)
    }

    Ok(())
}

