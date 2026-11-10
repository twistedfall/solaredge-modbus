use modbus::{Client as _, tcp};

use crate::der_ac::DerAcClient;
use crate::error::Error;
use crate::meter::MeterClient;
use crate::transport::{Connection, connect};

const SLOT1_BASE: u16 = 40121;
const SLOT_SPACING: u16 = 174;

/// SolarEdge meter positions in register order. Enabled meters are packed into these
/// positions; the numbers do not necessarily match the inverter's configured meter IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum SlotNumber {
	One = 1,
	Two = 2,
	Three = 3,
}

impl SlotNumber {
	/// All possible [`SlotNumber`]s, in register order
	pub const ALL: [Self; 3] = [Self::One, Self::Two, Self::Three];
}

/// A typed client for a populated meter slot, or an empty position
///
/// Use [`crate::TcpClient::open_slot`] to borrow an inverter's existing session.
/// Once the slot client is dropped, that session can read the inverter or another slot.
pub enum Slot<'a> {
	Meter(MeterClient<'a>),
	DerAc(DerAcClient<'a>),
	Empty,
}

impl Slot<'static> {
	/// Open a slot on a new connection. Prefer [`crate::TcpClient::open_slot`] when
	/// polling inverter measurements and several slots on a single-session device.
	pub fn open(address: &str, port: u16, device_id: u8, slot: SlotNumber) -> Result<Self, Error> {
		Self::from_connection(Connection::Owned(connect(address, port, device_id)?), slot)
	}
}

impl<'a> Slot<'a> {
	pub(crate) fn from_connection(mut connection: Connection<'a>, slot: SlotNumber) -> Result<Self, Error> {
		let (base, header) = locate_slot(&mut connection, slot)?;
		let Some([model_id, length]) = header else {
			return Ok(Self::Empty);
		};
		match model_id {
			0 | u16::MAX => Ok(Self::Empty),
			1 => {
				validate_length(model_id, length, 65)?;
				let Some([meter_id, meter_length]) = read_header(&mut connection, base + 67)? else {
					return Ok(Self::Empty);
				};
				match meter_id {
					0 | u16::MAX => return Ok(Self::Empty),
					201..=204 => validate_length(meter_id, meter_length, 105)?,
					_ => return Err(Error::UnsupportedSlotModel(meter_id)),
				}
				// Some devices expose headers for an unoccupied position. Confirm that
				// its common block responds too, without hiding communication failures.
				match connection.read_holding_registers(base + 2, 1) {
					Ok(_) => Ok(Self::Meter(MeterClient::from_connection(connection, base, meter_id))),
					Err(error) if is_empty_slot_error(&error) => Ok(Self::Empty),
					Err(error) => Err(error.into()),
				}
			}
			701 => {
				validate_length(model_id, length, 153)?;
				Ok(Self::DerAc(DerAcClient::from_connection(connection, base)))
			}
			_ => Err(Error::UnsupportedSlotModel(model_id)),
		}
	}
}

fn locate_slot(client: &mut tcp::Transport, slot: SlotNumber) -> Result<(u16, Option<[u16; 2]>), Error> {
	let first_header = read_header(client, SLOT1_BASE)?;
	let extension_size = match first_header {
		// Synergy's model 160 precedes the meters. Its payload is 48 or 68
		// registers, shifting every meter by 50 or 70 including the header.
		Some([160, length @ (48 | 68)]) => length + 2,
		Some([160, length]) => return Err(Error::InvalidModelLength { model_id: 160, length }),
		_ => 0,
	};
	let base = SLOT1_BASE + extension_size + (slot as u16 - 1) * SLOT_SPACING;
	let header = if base == SLOT1_BASE {
		first_header
	} else {
		read_header(client, base)?
	};
	Ok((base, header))
}

fn read_header(client: &mut tcp::Transport, base: u16) -> Result<Option<[u16; 2]>, Error> {
	match client.read_holding_registers(base, 2) {
		Ok(registers) => Ok(Some([registers[0], registers[1]])),
		Err(error) if is_empty_slot_error(&error) => Ok(None),
		Err(error) => Err(error.into()),
	}
}

fn validate_length(model_id: u16, length: u16, expected: u16) -> Result<(), Error> {
	if length == expected {
		Ok(())
	} else {
		Err(Error::InvalidModelLength { model_id, length })
	}
}

fn is_empty_slot_error(error: &modbus::Error) -> bool {
	// A timeout or a server failure does not prove that a slot is empty.
	matches!(error, modbus::Error::Exception(modbus::ExceptionCode::IllegalDataAddress))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_an_unmapped_address_means_an_empty_slot() {
		assert!(is_empty_slot_error(&modbus::Error::Exception(
			modbus::ExceptionCode::IllegalDataAddress
		)));
		assert!(!is_empty_slot_error(&modbus::Error::Exception(
			modbus::ExceptionCode::SlaveOrServerFailure
		)));
		assert!(!is_empty_slot_error(&modbus::Error::Io(std::io::Error::from(
			std::io::ErrorKind::TimedOut
		))));
		assert!(!is_empty_slot_error(&modbus::Error::Io(std::io::Error::from(
			std::io::ErrorKind::WouldBlock
		))));
	}
}
