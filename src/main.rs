use libc::{IFNAMSIZ, c_char, c_int};
use std::fs::File;
use std::io::Read;
use std::os::unix::io::FromRawFd;

unsafe extern "C" {
    fn tun_create(devname: *const c_char) -> c_int;
}

fn get_fd() -> c_int {
    // Add error handling
    let iface_name = b"eth0";

    let mut buffer = [0u8; IFNAMSIZ];

    if iface_name.len() > IFNAMSIZ - 1 {
        panic!("Name of interface is over IFNAMSIZ bytes"); // ToDo: remove panic from the code, add normal error handling
    }

    buffer[..iface_name.len()].copy_from_slice(iface_name);

    let fd = unsafe { tun_create(buffer.as_ptr() as *const c_char) };

    fd
}

fn read_bytes(fd: c_int) -> Vec<u8> {
    let mut file = unsafe { File::from_raw_fd(fd) };
    let mut buffer = [0u8; 65535];
    let mut package = Vec::new();

    loop {
        match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                if n <= 4 {
                    continue;
                }
                let received_frame = &buffer[..n];
                //The IP title was cut off, it also needs to be read
                package = received_frame[4..n].to_vec();
            }
            Err(e) => eprintln!("An error occurred while reading the package: {}", e),
        }
    }

    package
}

fn main() {
    let fd = get_fd();
    let package = read_bytes(fd);
    println!("Bytes received: {}", package.len())
}
