use modbus::tcp;

use crate::error::Error;
use crate::register::{EnergyCounter, Register, RegisterResponse, Scaled};
use crate::synergy::SynergyClient;
use crate::transport::Connection;
use crate::{Slot, SlotNumber};

pub struct TcpClient {
	client: tcp::Transport,
}

impl TcpClient {
	pub fn new(address: &str, port: u16, device_id: u8) -> Result<Self, Error> {
		Ok(Self {
			client: crate::transport::connect(address, port, device_id)?,
		})
	}

	#[cfg(feature = "discover")]
	/// Connects using the discovered addresses, trying alternatives on failure
	pub fn new_from_host_info(host_info: &crate::SolaredgeHostInfo) -> Result<Self, Error> {
		let mut last_error = None;
		for address in &host_info.addresses {
			match Self::new(&address.to_string(), host_info.port, host_info.modbus_id) {
				Ok(client) => return Ok(client),
				Err(error) => last_error = Some(error),
			}
		}
		match last_error {
			Some(error) => Err(error),
			None => Self::new(&host_info.hostname, host_info.port, host_info.modbus_id),
		}
	}

	/// Borrow this session to read a meter slot. Dropping the slot client releases
	/// the borrow, allowing inverter reads or another slot to use the same socket.
	pub fn open_slot(&mut self, slot: SlotNumber) -> Result<Slot<'_>, Error> {
		Slot::from_connection(Connection::Borrowed(&mut self.client), slot)
	}

	/// Borrow this session to read the Synergy extension, if model 160 is present
	pub fn open_synergy(&mut self) -> Result<Option<SynergyClient<'_>>, Error> {
		SynergyClient::from_connection(Connection::Borrowed(&mut self.client))
	}

	/// Value = "SunS" (0x53756e53). Uniquely identifies this as a SunSpec MODBUS Map
	pub fn spec_id(&mut self) -> Result<String, Error> {
		SunspecReg::C_SunSpec_ID.read(&mut self.client, 0)?.string()
	}

	/// Value = 0x0001. Uniquely identifies this as a SunSpec Common Model Block
	pub fn model_id(&mut self) -> Result<u16, Error> {
		SunspecReg::C_SunSpec_DID.read(&mut self.client, 0)?.u16()
	}

	/// Value Registered with SunSpec = "SolarEdge "
	pub fn manufacturer(&mut self) -> Result<String, Error> {
		SunspecReg::C_Manufacturer.read(&mut self.client, 0)?.string()
	}

	/// SolarEdge Specific Value
	pub fn model(&mut self) -> Result<String, Error> {
		SunspecReg::C_Model.read(&mut self.client, 0)?.string()
	}

	/// SolarEdge Specific Value
	pub fn version(&mut self) -> Result<String, Error> {
		SunspecReg::C_Version.read(&mut self.client, 0)?.string()
	}

	/// SolarEdge Unique Value
	pub fn serial_number(&mut self) -> Result<String, Error> {
		SunspecReg::C_SerialNumber.read(&mut self.client, 0)?.string()
	}

	/// MODBUS Unit ID
	pub fn device_address(&mut self) -> Result<u16, Error> {
		SunspecReg::C_DeviceAddress.read(&mut self.client, 0)?.u16()
	}

	pub fn phase_count(&mut self) -> Result<PhaseCount, Error> {
		let val = SunspecReg::I_PhaseCount.read(&mut self.client, 0)?.u16()?;
		PhaseCount::from_u16(val).ok_or(Error::InvalidPhaseCountValue(val))
	}

	/// Amps AC Total Current value
	pub fn ac_current(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_Current.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Current_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Amps AC Phase A Current value
	pub fn ac_current_a(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_CurrentA.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Current_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Amps AC Phase B Current value
	pub fn ac_current_b(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_CurrentB.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Current_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Amps AC Phase C Current value
	pub fn ac_current_c(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_CurrentC.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Current_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Volts AC Voltage Phase AB value
	pub fn ac_voltage_ab(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_VoltageAB.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Voltage_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Volts AC Voltage Phase BC value
	pub fn ac_voltage_bc(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_VoltageBC.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Voltage_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Volts AC Voltage Phase CA value
	pub fn ac_voltage_ca(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_VoltageCA.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Voltage_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Volts AC Voltage Phase A to N value
	pub fn ac_voltage_an(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_VoltageAN.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Voltage_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Volts AC Voltage Phase B to N value
	pub fn ac_voltage_bn(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_VoltageBN.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Voltage_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Volts AC Voltage Phase C to N value
	pub fn ac_voltage_cn(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_VoltageCN.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Voltage_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Watts AC Power value
	pub fn ac_power(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_Power.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Power_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Hertz AC Frequency value
	pub fn ac_frequency(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_Frequency.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Frequency_SF)?;
		val.u16()?.scaled(scale)
	}

	/// VA Apparent Power
	pub fn ac_va(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_VA.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_VA_SF)?;
		val.i16()?.scaled(scale)
	}

	/// VAR Reactive Power
	pub fn ac_var(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_VAR2.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_VAR_SF2)?;
		val.i16()?.scaled(scale)
	}

	/// Power Factor
	pub fn power_factor(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_AC_PF1.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_PF_SF1)?;
		val.i16()?.scaled(scale)
	}

	/// WattHours AC Lifetime Energy production
	pub fn energy_wh(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = SunspecReg::I_AC_Energy_WH.read_with_scale(&mut self.client, 0, SunspecReg::I_AC_Energy_WH_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Amps DC Current value
	pub fn dc_current(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_DC_Current.read_with_scale(&mut self.client, 0, SunspecReg::I_DC_Current_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Volts DC Voltage value
	pub fn dc_voltage(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_DC_Voltage.read_with_scale(&mut self.client, 0, SunspecReg::I_DC_Voltage_SF)?;
		val.u16()?.scaled(scale)
	}

	/// Watts DC Power value
	pub fn dc_power(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_DC_Power.read_with_scale(&mut self.client, 0, SunspecReg::I_DC_Power_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Degrees C Heat Sink Temperature
	pub fn temp_sink(&mut self) -> Result<f64, Error> {
		let (val, scale) = SunspecReg::I_Temp_Sink.read_with_scale(&mut self.client, 0, SunspecReg::I_Temp_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Operating State
	pub fn status(&mut self) -> Result<InverterStatus, Error> {
		let val = SunspecReg::I_Status.read(&mut self.client, 0)?.u16()?;
		Ok(InverterStatus::from_u16(val))
	}

	/// Vendor-defined operating state and error codes. For error description, meaning, and troubleshooting, refer to the SolarEdge
	/// Installation Guide.
	pub fn status_vendor(&mut self) -> Result<u16, Error> {
		SunspecReg::I_Status_Vendor.read(&mut self.client, 0)?.u16()
	}

	/// Vendor-defined operating state and error codes. For error description, meaning, and troubleshooting, refer to the SolarEdge
	/// Installation Guide, 16MSB for controller type (3x, 8x, 18x) and 16 LSB for error code.
	pub fn status_vendor4(&mut self) -> Result<u32, Error> {
		SunspecReg::I_Status_Vendor4.read(&mut self.client, 0)?.u32()
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseCount {
	SinglePhase,
	SplitPhase,
	ThreePhase,
}

impl PhaseCount {
	pub fn from_u16(value: u16) -> Option<Self> {
		match value {
			101 => Some(PhaseCount::SinglePhase),
			102 => Some(PhaseCount::SplitPhase),
			103 => Some(PhaseCount::ThreePhase),
			_ => None,
		}
	}
}

#[derive(Debug, Clone, Copy)]
pub enum InverterStatus {
	Off,
	/// Sleeping (auto-shutdown) – Night mode
	Sleeping,
	/// Grid Monitoring/wake-up
	Starting,
	/// Inverter is ON and producing power
	Mppt,
	/// Production (curtailed)
	Throttled,
	ShuttingDown,
	Fault,
	/// Maintenance/setup
	Standby,
	/// Vendor-specific status, refer to SolarEdge Installation Guide
	Vendor(u16),
}

impl InverterStatus {
	pub fn from_u16(value: u16) -> Self {
		match value {
			1 => InverterStatus::Off,
			2 => InverterStatus::Sleeping,
			3 => InverterStatus::Starting,
			4 => InverterStatus::Mppt,
			5 => InverterStatus::Throttled,
			6 => InverterStatus::ShuttingDown,
			7 => InverterStatus::Fault,
			8 => InverterStatus::Standby,
			v => InverterStatus::Vendor(v),
		}
	}
}

#[derive(Debug, Clone, Copy)]
#[allow(non_camel_case_types)]
enum SunspecReg {
	/// Value = "SunS" (0x53756e53). Uniquely identifies this as a SunSpec MODBUS Map
	C_SunSpec_ID = 40000,
	/// Value = 0x0001. Uniquely identifies this as a SunSpec Common Model Block
	C_SunSpec_DID = 40002,
	/// Value Registered with SunSpec = "SolarEdge "
	C_Manufacturer = 40004,
	/// SolarEdge Specific Value
	C_Model = 40020,
	/// SolarEdge Specific Value
	C_Version = 40044,
	/// SolarEdge Unique Value
	C_SerialNumber = 40052,
	/// MODBUS Unit ID
	C_DeviceAddress = 40068,
	/// 101 = single phase
	/// 102 = split phase
	/// 103 = three phase
	I_PhaseCount = 40069,
	/// Amps AC Total Current value
	I_AC_Current = 40071,
	/// Amps AC Phase A Current value
	I_AC_CurrentA = 40072,
	/// Amps AC Phase B Current value
	I_AC_CurrentB = 40073,
	/// Amps AC Phase C Current value
	I_AC_CurrentC = 40074,
	/// AC Current scale factor
	I_AC_Current_SF = 40075,
	/// Volts AC Voltage Phase AB value
	I_AC_VoltageAB = 40076,
	/// Volts AC Voltage Phase BC value
	I_AC_VoltageBC = 40077,
	/// Volts AC Voltage Phase CA value
	I_AC_VoltageCA = 40078,
	/// Volts AC Voltage Phase A to N value
	I_AC_VoltageAN = 40079,
	/// Volts AC Voltage Phase B to N value
	I_AC_VoltageBN = 40080,
	/// Volts AC Voltage Phase C to N value
	I_AC_VoltageCN = 40081,
	/// AC Voltage scale factor
	I_AC_Voltage_SF = 40082,
	/// Watts AC Power value
	I_AC_Power = 40083,
	/// AC Power scale factor
	I_AC_Power_SF = 40084,
	/// Hertz AC Frequency value
	I_AC_Frequency = 40085,
	/// Scale factor
	I_AC_Frequency_SF = 40086,
	/// VA Apparent Power
	I_AC_VA = 40087,
	/// Scale factor
	I_AC_VA_SF = 40088,
	/// VAR Reactive Power
	I_AC_VAR2 = 40089,
	/// Scale factor
	I_AC_VAR_SF2 = 40090,
	/// Power Factor
	I_AC_PF1 = 40091,
	/// Scale factor
	I_AC_PF_SF1 = 40092,
	/// WattHours AC Lifetime Energy production
	I_AC_Energy_WH = 40093,
	/// Signed SunSpec WH_SF, despite the SolarEdge table's uint16 label
	I_AC_Energy_WH_SF = 40095,
	/// Amps DC Current value
	I_DC_Current = 40096,
	/// Scale factor
	I_DC_Current_SF = 40097,
	/// Volts DC Voltage value
	I_DC_Voltage = 40098,
	/// Scale factor
	I_DC_Voltage_SF = 40099,
	/// Watts DC Power value
	I_DC_Power = 40100,
	/// Scale factor
	I_DC_Power_SF = 40101,
	/// Degrees C Heat Sink Temperature
	I_Temp_Sink = 40103,
	/// Scale factor
	I_Temp_SF = 40106,
	/// Operating State
	I_Status = 40107,
	/// Vendor-defined operating state and error codes. For error description, meaning, and troubleshooting, refer to the SolarEdge
	/// Installation Guide.
	I_Status_Vendor = 40108,
	/// Vendor-defined operating state and error codes. For error description, meaning, and troubleshooting, refer to the SolarEdge
	/// Installation Guide, 16MSB for controller type (3x, 8x, 18x) and 16 LSB for error code.
	I_Status_Vendor4 = 40119,
}

impl Register for SunspecReg {
	#[inline(always)]
	fn address(&self) -> u16 {
		*self as u16
	}

	fn size(&self) -> u16 {
		match self {
			SunspecReg::C_Manufacturer | SunspecReg::C_Model | SunspecReg::C_SerialNumber => 16,
			SunspecReg::C_Version => 8,
			SunspecReg::C_SunSpec_ID | SunspecReg::I_AC_Energy_WH | SunspecReg::I_Status_Vendor4 => 2,
			SunspecReg::C_SunSpec_DID
			| SunspecReg::C_DeviceAddress
			| SunspecReg::I_PhaseCount
			| SunspecReg::I_AC_Current
			| SunspecReg::I_AC_CurrentA
			| SunspecReg::I_AC_CurrentB
			| SunspecReg::I_AC_CurrentC
			| SunspecReg::I_AC_Current_SF
			| SunspecReg::I_AC_VoltageAB
			| SunspecReg::I_AC_VoltageBC
			| SunspecReg::I_AC_VoltageCA
			| SunspecReg::I_AC_VoltageAN
			| SunspecReg::I_AC_VoltageBN
			| SunspecReg::I_AC_VoltageCN
			| SunspecReg::I_AC_Voltage_SF
			| SunspecReg::I_AC_Power
			| SunspecReg::I_AC_Power_SF
			| SunspecReg::I_AC_Frequency
			| SunspecReg::I_AC_Frequency_SF
			| SunspecReg::I_AC_VA
			| SunspecReg::I_AC_VA_SF
			| SunspecReg::I_AC_VAR2
			| SunspecReg::I_AC_VAR_SF2
			| SunspecReg::I_AC_PF1
			| SunspecReg::I_AC_PF_SF1
			| SunspecReg::I_AC_Energy_WH_SF
			| SunspecReg::I_DC_Current
			| SunspecReg::I_DC_Current_SF
			| SunspecReg::I_DC_Voltage
			| SunspecReg::I_DC_Voltage_SF
			| SunspecReg::I_DC_Power
			| SunspecReg::I_DC_Power_SF
			| SunspecReg::I_Temp_Sink
			| SunspecReg::I_Temp_SF
			| SunspecReg::I_Status
			| SunspecReg::I_Status_Vendor => 1,
		}
	}
}
