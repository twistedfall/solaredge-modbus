use modbus::tcp;

use crate::error::Error;
use crate::register::{Register, RegisterResponse, Scaled};
use crate::slot::read_header;
use crate::transport::Connection;

pub(crate) const SYNERGY_BASE: u16 = 40121;
const MODEL_ID: u16 = 160;
const FIXED_LENGTH: u16 = 8;
const UNIT_LENGTH: u16 = 20;
const TWO_UNIT_LENGTH: u16 = FIXED_LENGTH + 2 * UNIT_LENGTH;
const THREE_UNIT_LENGTH: u16 = FIXED_LENGTH + 3 * UNIT_LENGTH;

pub(crate) fn synergy_payload_length(header: Option<[u16; 2]>) -> Result<Option<u16>, Error> {
	match header {
		Some([MODEL_ID, length @ (TWO_UNIT_LENGTH | THREE_UNIT_LENGTH)]) => Ok(Some(length)),
		Some([MODEL_ID, length]) => Err(Error::InvalidModelLength {
			model_id: MODEL_ID,
			length,
		}),
		_ => Ok(None),
	}
}

/// Client for the SunSpec Multiple MPPT Inverter Extension on SolarEdge Synergy inverters
///
/// Register layout follows [SunSpec model 160]. The [SolarEdge technical note] describes
/// the supported registers and firmware.
///
/// Obtain this client through [`crate::TcpClient::open_synergy`].
///
/// [SunSpec model 160]: https://github.com/sunspec/models/blob/master/json/model_160.json
/// [SolarEdge technical note]: https://knowledge-center.solaredge.com/sites/kc/files/sunspec-implementation-technical-note.pdf#page=23
pub struct SynergyClient<'a> {
	client: Connection<'a>,
	model_length: u16,
	unit_count: u16,
}

impl<'a> SynergyClient<'a> {
	/// The validated SunSpec model ID (160)
	pub fn model_id(&self) -> u16 {
		MODEL_ID
	}

	/// The model payload length reported in the header, in registers
	///
	/// The header itself takes two additional registers. The payload is 48 registers
	/// for two units or 68 for three units.
	pub fn model_length(&self) -> u16 {
		self.model_length
	}

	/// The number of Synergy units reported by the inverter
	pub fn unit_count(&self) -> u16 {
		self.unit_count
	}

	/// Borrow the connection to read the unit at a zero-based index in register order
	pub fn unit(&mut self, index: u16) -> Option<SynergyUnit<'_>> {
		if index >= self.unit_count {
			return None;
		}
		let base = SYNERGY_BASE + 2 + FIXED_LENGTH + index * UNIT_LENGTH;
		Some(SynergyUnit {
			client: &mut self.client,
			base,
		})
	}

	pub(crate) fn from_connection(mut client: Connection<'a>) -> Result<Option<Self>, Error> {
		let header = read_header(&mut client, SYNERGY_BASE)?;
		let Some(model_length) = synergy_payload_length(header)? else {
			return Ok(None);
		};
		let unit_count = SynergyReg::Count.read(&mut *client, SYNERGY_BASE)?.u16()?;
		if unit_count != (model_length - FIXED_LENGTH) / UNIT_LENGTH {
			return Err(Error::InvalidSynergyUnitCount(unit_count));
		}
		Ok(Some(Self {
			client,
			model_length,
			unit_count,
		}))
	}
}

/// Measurements for one Synergy unit
///
/// Obtain this client through [`SynergyClient::unit`]. Unavailable values or scale
/// factors return [`Error::NotImplemented`].
pub struct SynergyUnit<'a> {
	client: &'a mut tcp::Transport,
	base: u16,
}

impl SynergyUnit<'_> {
	/// Synergy unit ID
	pub fn id(&mut self) -> Result<u16, Error> {
		UnitReg::Id.read(self.client, self.base)?.u16()
	}

	/// Synergy unit input ID string
	pub fn id_string(&mut self) -> Result<String, Error> {
		UnitReg::IdString.read(self.client, self.base)?.string()
	}

	/// DC current in amperes
	pub fn dc_current(&mut self) -> Result<f64, Error> {
		self.scaled_measurement(UnitReg::Current, SynergyReg::CurrentScale)
	}

	/// DC voltage in volts
	pub fn dc_voltage(&mut self) -> Result<f64, Error> {
		self.scaled_measurement(UnitReg::Voltage, SynergyReg::VoltageScale)
	}

	/// DC power in watts
	pub fn dc_power(&mut self) -> Result<f64, Error> {
		self.scaled_measurement(UnitReg::Power, SynergyReg::PowerScale)
	}

	/// Unit temperature in degrees Celsius
	pub fn temperature(&mut self) -> Result<i16, Error> {
		UnitReg::Temperature.read(self.client, self.base)?.i16()
	}

	fn scaled_measurement(&mut self, measurement: UnitReg, scale: SynergyReg) -> Result<f64, Error> {
		let value = measurement.read(self.client, self.base)?.u16()?;
		let scale = scale.read(self.client, SYNERGY_BASE)?[0] as i16;
		value.scaled(scale)
	}
}

/// Register offsets from the model 160 header at zero-based address 40121
///
/// The model ID is at offset 0 and the payload length is at offset 1. The fixed
/// block occupies offsets 2–9. SolarEdge leaves offsets 5–7 (`DCWH_SF`, `Evt`)
/// and 9 (`TmsPer`) unsupported. The first unit block starts at offset 10.
#[derive(Debug, Clone, Copy)]
enum SynergyReg {
	/// Signed DC current scale factor shared by all units (`DCA_SF`)
	CurrentScale = 2,
	/// Signed DC voltage scale factor shared by all units (`DCV_SF`)
	VoltageScale = 3,
	/// Signed DC power scale factor shared by all units (`DCW_SF`)
	PowerScale = 4,
	/// Number of Synergy units (`N`), either 2 or 3
	Count = 8,
}

impl Register for SynergyReg {
	#[inline(always)]
	fn address(&self) -> u16 {
		*self as u16
	}

	fn size(&self) -> u16 {
		1
	}
}

/// Register offsets from the start of each 20-register Synergy unit block
///
/// DC measurements use `raw × 10^SF` with the corresponding fixed-block scale
/// factor. SolarEdge leaves offsets 12–15 (`DCWH`, `Tms`) and 17–19 (`DCSt`,
/// `DCEvt`) unsupported.
#[derive(Debug, Clone, Copy)]
enum UnitReg {
	/// Unit identifier (`ID`, uint16)
	Id = 0,
	/// Unit input ID (`IDStr`, UTF-8 string, 8 registers)
	IdString = 1,
	/// DC current (`DCA`, uint16, A)
	Current = 9,
	/// DC voltage (`DCV`, uint16, V)
	Voltage = 10,
	/// DC power (`DCW`, uint16, W)
	Power = 11,
	/// Unit temperature (`Tmp`, int16, degrees Celsius)
	Temperature = 16,
}

impl Register for UnitReg {
	#[inline(always)]
	fn address(&self) -> u16 {
		*self as u16
	}

	fn size(&self) -> u16 {
		match self {
			Self::IdString => 8,
			Self::Id | Self::Current | Self::Voltage | Self::Power | Self::Temperature => 1,
		}
	}
}
