use std::io;
use std::net::{SocketAddr, ToSocketAddrs};
use std::ops::{Deref, DerefMut};
use std::time::Duration;

use modbus::tcp;

const TCP_TIMEOUT: Duration = Duration::from_secs(3);

pub fn connect(address: &str, port: u16, device_id: u8) -> io::Result<tcp::Transport> {
	connect_addresses((address, port).to_socket_addrs()?, device_id)
}

fn connect_addresses(addresses: impl IntoIterator<Item = SocketAddr>, device_id: u8) -> io::Result<tcp::Transport> {
	let mut last_error = io::Error::new(io::ErrorKind::AddrNotAvailable, "No addresses resolved for the inverter");
	for address in addresses {
		// modbus's timeout path tries only the first resolved address. Resolve once here
		// and pass each numeric IP separately so IPv4/IPv6 alternatives are all tried.
		let host = match address {
			SocketAddr::V6(address) if address.scope_id() != 0 => format!("{}%{}", address.ip(), address.scope_id()),
			_ => address.ip().to_string(),
		};
		match tcp::Transport::new_with_cfg(
			&host,
			tcp::Config {
				tcp_port: address.port(),
				modbus_uid: device_id,
				tcp_connect_timeout: Some(TCP_TIMEOUT),
				tcp_read_timeout: Some(TCP_TIMEOUT),
				tcp_write_timeout: Some(TCP_TIMEOUT),
			},
		) {
			Ok(transport) => return Ok(transport),
			Err(error) => last_error = error,
		}
	}
	Err(last_error)
}

/// Slot clients either own a standalone connection or borrow an inverter session
pub enum Connection<'a> {
	Owned(tcp::Transport),
	Borrowed(&'a mut tcp::Transport),
}

impl Deref for Connection<'_> {
	type Target = tcp::Transport;

	fn deref(&self) -> &Self::Target {
		match self {
			Self::Owned(transport) => transport,
			Self::Borrowed(transport) => transport,
		}
	}
}

impl DerefMut for Connection<'_> {
	fn deref_mut(&mut self) -> &mut Self::Target {
		match self {
			Self::Owned(transport) => transport,
			Self::Borrowed(transport) => transport,
		}
	}
}

#[cfg(test)]
mod tests {
	use std::net::TcpListener;

	use super::*;

	#[test]
	fn connection_tries_alternatives_and_handles_an_empty_address_list() {
		let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
		let unavailable = TcpListener::bind(("127.0.0.1", 0)).unwrap();
		let unavailable_address = unavailable.local_addr().unwrap();
		drop(unavailable);
		let transport = connect_addresses([unavailable_address, listener.local_addr().unwrap()], 1).unwrap();
		let (_stream, _) = listener.accept().unwrap();
		drop(transport);
		assert_eq!(
			connect_addresses([], 1).err().unwrap().kind(),
			io::ErrorKind::AddrNotAvailable
		);
	}
}
