use libc::{c_char, c_int, IFNAMSIZ};
use std::fs::File;
use std::io::Read;
use std::os::unix::io::FromRawFd;

static INTERFACE_NAME: &str = "eth0";

#[derive(Debug)]
pub struct Ipv4Header {
    pub version: u8,
    pub ihl: u8,
    pub tos: u8,
    pub total_len: u16,
    pub identification: u16,
    pub flags: u8,
    pub fragment_offset: u16,
    pub ttl: u8,
    pub protocol: u8,
    pub checksum: u16,
    pub src: [u8; 4],
    pub dst: [u8; 4],
}

unsafe extern "C" {
    fn tun_create(devname: *const c_char) -> c_int;
    fn iface_set_up(ifname: *const c_char) -> c_int;
}

fn tun_set_up() {
    let iface_name = INTERFACE_NAME.as_bytes();

    let mut buffer = [0u8; IFNAMSIZ];

    if iface_name.len() > IFNAMSIZ - 1 {
        panic!("Name of interface is over IFNAMSIZ bytes"); // ToDo: remove panic from the code, add normal error handling
    }

    buffer[..iface_name.len()].copy_from_slice(iface_name);

    let set_up_status = unsafe { iface_set_up(buffer.as_ptr() as *const c_char) };

    match set_up_status {
        0 => {
            println!("The interface {} was successfully set up", INTERFACE_NAME);
        }
        _ => return,
    }

    ()
}

fn get_fd() -> c_int {
    // Add error handling
    let iface_name = INTERFACE_NAME.as_bytes();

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
                package = buffer[..n].to_vec();
                println!("Bytes received: {}", package.len());
                println!("{:02x?}", package);
                let package_header = Ipv4Header {
                    version: package[0] >> 4,
                    ihl: package[0] & 0x0F,
                    tos: package[1],
                    total_len: u16::from_be_bytes([package[2], package[3]]),
                    identification: u16::from_be_bytes([package[4], package[5]]),
                    flags: (u16::from_be_bytes([package[6], package[7]]) >> 13) as u8,
                    fragment_offset: u16::from_be_bytes([package[6], package[7]]) & 0x1FFF,
                    ttl: package[8],
                    protocol: package[9],
                    checksum: u16::from_be_bytes([package[10], package[11]]),
                    src: package[12..16].try_into().unwrap(),
                    dst: package[16..20].try_into().unwrap(),
                };
                println!("{:#?}", package_header);
            }
            Err(e) => eprintln!("{}", e),
        }
    }
    package
}
fn main() {
    let fd = get_fd();
    tun_set_up();
    let _package = read_bytes(fd);
}
