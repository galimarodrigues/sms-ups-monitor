use crate::protocol::{Reading, STATUS_QUERY, STATUS_SIZE, parse_status};
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
    time::{Duration, Instant},
};

const DEVICE: &str = "/dev/serial/by-id/usb-Cypress_Semiconductor_USB_to_Serial-if00-port0";
const TIMEOUT: Duration = Duration::from_secs(2);

pub fn probe() -> Result<String, String> {
    let target = std::fs::canonicalize(DEVICE)
        .map_err(|e| format!("interface serial Cypress 04b4:5500 não encontrada ({e})"))?;
    Ok(format!(
        "Cypress 04b4:5500 · serial Linux · {}",
        target.display()
    ))
}

pub struct Cypress {
    device: std::fs::File,
}

impl Cypress {
    pub fn open() -> Result<Self, String> {
        if !Path::new(DEVICE).exists() {
            return Err("interface serial Cypress 04b4:5500 não encontrada".into());
        }
        let serial = Self::open_path(DEVICE)?;
        let lines: libc::c_int = libc::TIOCM_DTR | libc::TIOCM_RTS;
        if unsafe { libc::ioctl(serial.device.as_raw_fd(), libc::TIOCMBIS, &lines) } != 0 {
            return Err(format!(
                "falha ao ativar DTR/RTS ({})",
                std::io::Error::last_os_error()
            ));
        }
        // Aguarda a configuração chegar ao conversor antes da primeira consulta.
        std::thread::sleep(Duration::from_millis(300));
        Ok(serial)
    }

    fn open_path(path: &str) -> Result<Self, String> {
        let device = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
            .open(path)
            .map_err(|e| format!("falha ao abrir {path} ({e})"))?;
        let fd = device.as_raw_fd();
        // Um único coletor deve acessar o conversor por vez.
        if unsafe { libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(format!(
                "interface serial já está em uso ({})",
                std::io::Error::last_os_error()
            ));
        }
        let mut settings = std::mem::MaybeUninit::<libc::termios>::uninit();
        if unsafe { libc::tcgetattr(fd, settings.as_mut_ptr()) } != 0 {
            return Err(format!(
                "falha ao ler configuração serial ({})",
                std::io::Error::last_os_error()
            ));
        }
        let mut settings = unsafe { settings.assume_init() };
        unsafe {
            libc::cfmakeraw(&mut settings);
            libc::cfsetispeed(&mut settings, libc::B2400);
            libc::cfsetospeed(&mut settings, libc::B2400);
        }
        settings.c_cflag |= libc::CLOCAL | libc::CREAD;
        settings.c_cflag &= !(libc::CSTOPB | libc::PARENB | libc::CSIZE | libc::CRTSCTS);
        settings.c_cflag |= libc::CS8;
        if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &settings) } != 0 {
            return Err(format!(
                "falha ao configurar serial 2400 8N1 ({})",
                std::io::Error::last_os_error()
            ));
        }
        Ok(Self { device })
    }

    pub fn read(&self, trace: bool) -> Result<Reading, String> {
        let fd = self.device.as_raw_fd();
        if unsafe { libc::tcflush(fd, libc::TCIFLUSH) } != 0 {
            return Err(format!(
                "falha ao limpar entrada serial ({})",
                std::io::Error::last_os_error()
            ));
        }
        let mut device = &self.device;
        device
            .write_all(&STATUS_QUERY)
            .map_err(|e| format!("falha ao enviar consulta SMS ({e})"))?;
        if unsafe { libc::tcdrain(fd) } != 0 {
            return Err(format!(
                "falha ao concluir envio serial ({})",
                std::io::Error::last_os_error()
            ));
        }
        let deadline = Instant::now() + TIMEOUT;
        let mut frame = Vec::with_capacity(STATUS_SIZE);
        while frame.len() < STATUS_SIZE {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(format!(
                    "tempo de resposta esgotado ({} de {STATUS_SIZE} bytes SMS)",
                    frame.len()
                ));
            }
            let mut poll = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            let result = unsafe { libc::poll(&mut poll, 1, remaining.as_millis().max(1) as i32) };
            if result < 0 {
                return Err(format!(
                    "falha ao aguardar serial ({})",
                    std::io::Error::last_os_error()
                ));
            }
            if result == 0 {
                continue;
            }
            if poll.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0 {
                return Err("interface serial desconectada".into());
            }
            let mut buf = [0; STATUS_SIZE];
            match device.read(&mut buf[..STATUS_SIZE - frame.len()]) {
                Ok(0) => return Err("interface serial desconectada".into()),
                Ok(n) => {
                    if trace {
                        eprintln!("Serial RX {:02x?}", &buf[..n]);
                    }
                    frame.extend_from_slice(&buf[..n]);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
                Err(e) => return Err(format!("falha ao ler serial ({e})")),
            }
        }
        parse_status(&frame).map_err(str::to_owned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::CStr, os::fd::FromRawFd, thread};

    #[test]
    fn exchanges_query_and_fragmented_response_over_serial() {
        let mut master = -1;
        let mut slave = -1;
        assert_eq!(
            unsafe {
                libc::openpty(
                    &mut master,
                    &mut slave,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null(),
                )
            },
            0
        );
        let mut name = [0_i8; 256];
        assert_eq!(
            unsafe { libc::ttyname_r(slave, name.as_mut_ptr(), name.len()) },
            0
        );
        let path = unsafe { CStr::from_ptr(name.as_ptr()) }.to_str().unwrap();
        let serial = Cypress::open_path(path).unwrap();
        unsafe {
            libc::close(slave);
        }
        let worker = thread::spawn(move || {
            let mut peer = unsafe { std::fs::File::from_raw_fd(master) };
            let mut query = [0; 7];
            peer.read_exact(&mut query).unwrap();
            assert_eq!(query, STATUS_QUERY);
            let frame = [
                0x3d, 0, 0, 0x04, 0xd8, 0x04, 0x60, 0, 0x64, 0x02, 0x58, 0x03, 0xe8, 0x01, 0x22,
                0x09, 0xae, 0x0d,
            ];
            peer.write_all(&frame[..7]).unwrap();
            thread::sleep(Duration::from_millis(20));
            peer.write_all(&frame[7..]).unwrap();
            thread::sleep(Duration::from_millis(20));
        });
        let reading = serial.read(false).unwrap();
        assert_eq!(reading.input_voltage(), 124.0);
        assert_eq!(reading.output_voltage(), 112.0);
        worker.join().unwrap();
    }
}
