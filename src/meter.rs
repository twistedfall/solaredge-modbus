use modbus::Client as _;

use crate::error::Error;
use crate::register::{EnergyCounter, Register, RegisterResponse, Scaled};
use crate::transport::Connection;

/// Client for a SunSpec AC meter slot in a SolarEdge inverter (models 201–204)
///
/// Register layout: [SunSpec model 203].
/// SolarEdge-specific implementation details: [SunSpec Implementation Technical Note].
///
/// Obtain this client through [`crate::Slot::open`] or [`crate::TcpClient::open_slot`].
///
/// Unavailable measurements or scale factors return [`Error::NotImplemented`].
/// Energy getters return [`EnergyCounter`] to preserve the exact integer and scale.
/// SolarEdge meters may report zero for an unsupported or invalid accumulator,
/// including an unmeasured phase. A zero counter can also be a valid reading.
///
/// [SunSpec model 203]: https://github.com/sunspec/models/blob/master/json/model_203.json
/// [SunSpec Implementation Technical Note]: https://knowledge-center.solaredge.com/sites/kc/files/sunspec-implementation-technical-note.pdf
pub struct MeterClient<'a> {
	client: Connection<'a>,
	base: u16,
	model_id: u16,
}

impl<'a> MeterClient<'a> {
	/// The validated SunSpec meter model ID (201–204)
	pub fn model_id(&self) -> u16 {
		self.model_id
	}

	/// Meter manufacturer registered with SunSpec (32 characters)
	pub fn manufacturer(&mut self) -> Result<String, Error> {
		MeterReg::C_Manufacturer.read(&mut *self.client, self.base)?.string()
	}

	/// Manufacturer-specific meter model (32 characters)
	pub fn model(&mut self) -> Result<String, Error> {
		MeterReg::C_Model.read(&mut *self.client, self.base)?.string()
	}

	/// Manufacturer-specific options, including the configured meter type (16 characters)
	pub fn option(&mut self) -> Result<String, Error> {
		MeterReg::C_Option.read(&mut *self.client, self.base)?.string()
	}

	/// Meter firmware version (16 characters)
	pub fn version(&mut self) -> Result<String, Error> {
		MeterReg::C_Version.read(&mut *self.client, self.base)?.string()
	}

	/// Manufacturer-assigned meter serial number (32 characters)
	pub fn serial_number(&mut self) -> Result<String, Error> {
		MeterReg::C_SerialNumber.read(&mut *self.client, self.base)?.string()
	}

	/// Modbus device address
	pub fn device_address(&mut self) -> Result<u16, Error> {
		MeterReg::C_DeviceAddress.read(&mut *self.client, self.base)?.u16()
	}

	/// Total AC current (A)
	pub fn ac_current(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Current.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Current_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase A AC current (A)
	pub fn ac_current_a(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Current_A.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Current_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase B AC current (A)
	pub fn ac_current_b(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Current_B.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Current_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase C AC current (A)
	pub fn ac_current_c(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Current_C.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Current_SF)?;
		val.i16()?.scaled(scale)
	}

	/// AC line-to-neutral voltage averaged over active phases (V)
	pub fn ac_voltage_ln(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Voltage_LN.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Voltage_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase A-N line-to-neutral voltage (V)
	pub fn ac_voltage_an(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Voltage_AN.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Voltage_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase B-N line-to-neutral voltage (V)
	pub fn ac_voltage_bn(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Voltage_BN.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Voltage_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase C-N line-to-neutral voltage (V)
	pub fn ac_voltage_cn(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Voltage_CN.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Voltage_SF)?;
		val.i16()?.scaled(scale)
	}

	/// AC line-to-line voltage averaged over active phases (V)
	///
	/// Returns [`Error::NotImplemented`] on SolarEdge meters, which do not provide line-to-line voltages.
	pub fn ac_voltage_ll(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Voltage_LL.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Voltage_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase A-B line-to-line voltage (V)
	///
	/// Returns [`Error::NotImplemented`] on SolarEdge meters, which do not provide line-to-line voltages.
	pub fn ac_voltage_ab(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Voltage_AB.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Voltage_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase B-C line-to-line voltage (V)
	///
	/// Returns [`Error::NotImplemented`] on SolarEdge meters, which do not provide line-to-line voltages.
	pub fn ac_voltage_bc(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Voltage_BC.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Voltage_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase C-A line-to-line voltage (V)
	///
	/// Returns [`Error::NotImplemented`] on SolarEdge meters, which do not provide line-to-line voltages.
	pub fn ac_voltage_ca(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Voltage_CA.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Voltage_SF)?;
		val.i16()?.scaled(scale)
	}

	/// AC frequency (Hz)
	pub fn ac_frequency(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Freq.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Freq_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Total real power (W)
	pub fn ac_power(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Power.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Power_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase A real power (W)
	pub fn ac_power_a(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Power_A.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Power_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase B real power (W)
	pub fn ac_power_b(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Power_B.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Power_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase C real power (W)
	pub fn ac_power_c(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_Power_C.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_Power_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Total apparent power (VA)
	pub fn ac_va(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_VA.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_VA_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase A apparent power (VA)
	pub fn ac_va_a(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_VA_A.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_VA_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase B apparent power (VA)
	pub fn ac_va_b(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_VA_B.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_VA_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase C apparent power (VA)
	pub fn ac_va_c(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_VA_C.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_VA_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Total reactive power (var)
	pub fn ac_var(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_VAR.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_VAR_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase A reactive power (var)
	pub fn ac_var_a(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_VAR_A.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_VAR_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase B reactive power (var)
	pub fn ac_var_b(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_VAR_B.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_VAR_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase C reactive power (var)
	pub fn ac_var_c(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_VAR_C.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_VAR_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Total power factor (%)
	pub fn power_factor(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_PF.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_PF_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase A power factor (%)
	pub fn power_factor_a(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_PF_A.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_PF_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase B power factor (%)
	pub fn power_factor_b(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_PF_B.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_PF_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Phase C power factor (%)
	pub fn power_factor_c(&mut self) -> Result<f64, Error> {
		let (val, scale) = MeterReg::M_AC_PF_C.read_with_scale(&mut *self.client, self.base, MeterReg::M_AC_PF_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Accumulated real energy exported, all phases (Wh)
	pub fn exported_wh(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Exported.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_W_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase A accumulated real energy exported (Wh)
	pub fn exported_wh_a(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Exported_A.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_W_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase B accumulated real energy exported (Wh)
	pub fn exported_wh_b(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Exported_B.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_W_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase C accumulated real energy exported (Wh)
	pub fn exported_wh_c(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Exported_C.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_W_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Accumulated real energy imported, all phases (Wh)
	pub fn imported_wh(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Imported.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_W_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase A accumulated real energy imported (Wh)
	pub fn imported_wh_a(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Imported_A.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_W_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase B accumulated real energy imported (Wh)
	pub fn imported_wh_b(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Imported_B.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_W_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase C accumulated real energy imported (Wh)
	pub fn imported_wh_c(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Imported_C.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_W_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Accumulated apparent energy exported, all phases (VAh)
	pub fn exported_vah(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Exported_VA.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VA_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase A accumulated apparent energy exported (VAh)
	pub fn exported_vah_a(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Exported_VA_A.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VA_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase B accumulated apparent energy exported (VAh)
	pub fn exported_vah_b(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Exported_VA_B.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VA_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase C accumulated apparent energy exported (VAh)
	pub fn exported_vah_c(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Exported_VA_C.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VA_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Accumulated apparent energy imported, all phases (VAh)
	pub fn imported_vah(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Imported_VA.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VA_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase A accumulated apparent energy imported (VAh)
	pub fn imported_vah_a(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Imported_VA_A.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VA_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase B accumulated apparent energy imported (VAh)
	pub fn imported_vah_b(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Imported_VA_B.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VA_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase C accumulated apparent energy imported (VAh)
	pub fn imported_vah_c(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Imported_VA_C.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VA_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Accumulated reactive energy imported in quadrant 1, all phases (varh)
	pub fn imported_varh_q1(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Import_VARh_Q1.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase A accumulated reactive energy imported in quadrant 1 (varh)
	pub fn imported_varh_q1_a(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Import_VARh_Q1A.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase B accumulated reactive energy imported in quadrant 1 (varh)
	pub fn imported_varh_q1_b(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Import_VARh_Q1B.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase C accumulated reactive energy imported in quadrant 1 (varh)
	pub fn imported_varh_q1_c(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Import_VARh_Q1C.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Accumulated reactive energy imported in quadrant 2, all phases (varh)
	pub fn imported_varh_q2(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Import_VARh_Q2.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase A accumulated reactive energy imported in quadrant 2 (varh)
	pub fn imported_varh_q2_a(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Import_VARh_Q2A.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase B accumulated reactive energy imported in quadrant 2 (varh)
	pub fn imported_varh_q2_b(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Import_VARh_Q2B.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase C accumulated reactive energy imported in quadrant 2 (varh)
	pub fn imported_varh_q2_c(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Import_VARh_Q2C.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Accumulated reactive energy exported in quadrant 3, all phases (varh)
	pub fn exported_varh_q3(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Export_VARh_Q3.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase A accumulated reactive energy exported in quadrant 3 (varh)
	pub fn exported_varh_q3_a(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Export_VARh_Q3A.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase B accumulated reactive energy exported in quadrant 3 (varh)
	pub fn exported_varh_q3_b(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Export_VARh_Q3B.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase C accumulated reactive energy exported in quadrant 3 (varh)
	pub fn exported_varh_q3_c(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Export_VARh_Q3C.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Accumulated reactive energy exported in quadrant 4, all phases (varh)
	pub fn exported_varh_q4(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Export_VARh_Q4.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase A accumulated reactive energy exported in quadrant 4 (varh)
	pub fn exported_varh_q4_a(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Export_VARh_Q4A.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase B accumulated reactive energy exported in quadrant 4 (varh)
	pub fn exported_varh_q4_b(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Export_VARh_Q4B.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Phase C accumulated reactive energy exported in quadrant 4 (varh)
	pub fn exported_varh_q4_c(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = MeterReg::M_Export_VARh_Q4C.read_with_scale(&mut *self.client, self.base, MeterReg::M_Energy_VAR_SF)?;
		EnergyCounter::new(u64::from(val.acc32()), scale)
	}

	/// Meter event flags (bitmask)
	pub fn events(&mut self) -> Result<u32, Error> {
		MeterReg::M_Events.read(&mut *self.client, self.base)?.u32()
	}

	/// Read total real power (W) and A–B line-to-line voltage (V)
	///
	/// Returns `(power, voltage)` with the meter's reported power sign, which depends on its
	/// configured role. For a grid import/export meter, negative power indicates export.
	/// SolarEdge meters omit line-to-line voltage. Use [`Self::grid_power_and_voltage_ln`] on those meters.
	pub fn grid_power_and_voltage(&mut self) -> Result<(f64, f64), Error> {
		self.power_and_voltage(MeterReg::M_AC_Voltage_AB)
	}

	/// Read total real power (W) and average line-to-neutral voltage (V)
	///
	/// Returns `(power, voltage)` with the same power sign as [`Self::grid_power_and_voltage`].
	pub fn grid_power_and_voltage_ln(&mut self) -> Result<(f64, f64), Error> {
		self.power_and_voltage(MeterReg::M_AC_Voltage_LN)
	}

	fn power_and_voltage(&mut self, voltage: MeterReg) -> Result<(f64, f64), Error> {
		let start = voltage.address();
		let end = MeterReg::M_AC_Power_SF.address();
		let val = self.client.read_holding_registers(self.base + start, end - start + 1)?;
		let voltage_scale = val[usize::from(MeterReg::M_AC_Voltage_SF.address() - start)] as i16;
		let power_scale = val[usize::from(end - start)] as i16;
		let power = val[usize::from(MeterReg::M_AC_Power.address() - start)..].i16()?;
		Ok((power.scaled(power_scale)?, val.i16()?.scaled(voltage_scale)?))
	}

	pub(crate) fn from_connection(client: Connection<'a>, base: u16, model_id: u16) -> Self {
		Self { client, base, model_id }
	}
}

/// Register offsets from the slot's common model header
///
/// SolarEdge uses a 65-register common block without the optional padding register.
/// The meter model header (DID=201–204, Length=105) is at offsets 67–68; data starts at 69.
/// Measurements use `raw × 10^SF` with the corresponding signed scale factor.
/// Instantaneous measurements are int16; energy counters are acc32 (2 registers).
#[derive(Debug, Clone, Copy)]
#[allow(non_camel_case_types)]
enum MeterReg {
	/// Meter manufacturer registered with SunSpec (32 characters)
	C_Manufacturer = 2,
	/// Manufacturer-specific meter model (32 characters)
	C_Model = 18,
	/// Manufacturer-specific options, including the configured meter type (16 characters)
	C_Option = 34,
	/// Meter firmware version (16 characters)
	C_Version = 42,
	/// Manufacturer-assigned meter serial number (32 characters)
	C_SerialNumber = 50,
	/// Modbus device address (uint16)
	C_DeviceAddress = 66,
	/// Total AC current (A)
	M_AC_Current = 69,
	/// Phase A AC current (A)
	M_AC_Current_A = 70,
	/// Phase B AC current (A)
	M_AC_Current_B = 71,
	/// Phase C AC current (A)
	M_AC_Current_C = 72,
	/// AC current scale factor for the total and all phases
	M_AC_Current_SF = 73,
	/// AC line-to-neutral voltage averaged over active phases (V)
	M_AC_Voltage_LN = 74,
	/// Phase A-N line-to-neutral voltage (V)
	M_AC_Voltage_AN = 75,
	/// Phase B-N line-to-neutral voltage (V)
	M_AC_Voltage_BN = 76,
	/// Phase C-N line-to-neutral voltage (V)
	M_AC_Voltage_CN = 77,
	/// AC line-to-line voltage averaged over active phases (V); unavailable on SolarEdge meters
	M_AC_Voltage_LL = 78,
	/// Phase A-B line-to-line voltage (V); unavailable on SolarEdge meters
	M_AC_Voltage_AB = 79,
	/// Phase B-C line-to-line voltage (V); unavailable on SolarEdge meters
	M_AC_Voltage_BC = 80,
	/// Phase C-A line-to-line voltage (V); unavailable on SolarEdge meters
	M_AC_Voltage_CA = 81,
	/// AC voltage scale factor for all line-to-line and line-to-neutral values
	M_AC_Voltage_SF = 82,
	/// AC frequency (Hz)
	M_AC_Freq = 83,
	/// AC frequency scale factor
	M_AC_Freq_SF = 84,
	/// Total real power (W)
	M_AC_Power = 85,
	/// Phase A real power (W)
	M_AC_Power_A = 86,
	/// Phase B real power (W)
	M_AC_Power_B = 87,
	/// Phase C real power (W)
	M_AC_Power_C = 88,
	/// Real power scale factor for the total and all phases
	M_AC_Power_SF = 89,
	/// Total apparent power (VA)
	M_AC_VA = 90,
	/// Phase A apparent power (VA)
	M_AC_VA_A = 91,
	/// Phase B apparent power (VA)
	M_AC_VA_B = 92,
	/// Phase C apparent power (VA)
	M_AC_VA_C = 93,
	/// Apparent power scale factor for the total and all phases
	M_AC_VA_SF = 94,
	/// Total reactive power (var)
	M_AC_VAR = 95,
	/// Phase A reactive power (var)
	M_AC_VAR_A = 96,
	/// Phase B reactive power (var)
	M_AC_VAR_B = 97,
	/// Phase C reactive power (var)
	M_AC_VAR_C = 98,
	/// Reactive power scale factor for the total and all phases
	M_AC_VAR_SF = 99,
	/// Total power factor (%)
	M_AC_PF = 100,
	/// Phase A power factor (%)
	M_AC_PF_A = 101,
	/// Phase B power factor (%)
	M_AC_PF_B = 102,
	/// Phase C power factor (%)
	M_AC_PF_C = 103,
	/// Power factor scale factor for the total and all phases
	M_AC_PF_SF = 104,
	/// Accumulated real energy exported, all phases (Wh)
	M_Exported = 105,
	/// Phase A accumulated real energy exported (Wh)
	M_Exported_A = 107,
	/// Phase B accumulated real energy exported (Wh)
	M_Exported_B = 109,
	/// Phase C accumulated real energy exported (Wh)
	M_Exported_C = 111,
	/// Accumulated real energy imported, all phases (Wh)
	M_Imported = 113,
	/// Phase A accumulated real energy imported (Wh)
	M_Imported_A = 115,
	/// Phase B accumulated real energy imported (Wh)
	M_Imported_B = 117,
	/// Phase C accumulated real energy imported (Wh)
	M_Imported_C = 119,
	/// Real energy scale factor for all exported and imported counters
	M_Energy_W_SF = 121,
	/// Accumulated apparent energy exported, all phases (VAh)
	M_Exported_VA = 122,
	/// Phase A accumulated apparent energy exported (VAh)
	M_Exported_VA_A = 124,
	/// Phase B accumulated apparent energy exported (VAh)
	M_Exported_VA_B = 126,
	/// Phase C accumulated apparent energy exported (VAh)
	M_Exported_VA_C = 128,
	/// Accumulated apparent energy imported, all phases (VAh)
	M_Imported_VA = 130,
	/// Phase A accumulated apparent energy imported (VAh)
	M_Imported_VA_A = 132,
	/// Phase B accumulated apparent energy imported (VAh)
	M_Imported_VA_B = 134,
	/// Phase C accumulated apparent energy imported (VAh)
	M_Imported_VA_C = 136,
	/// Apparent energy scale factor for all exported and imported counters
	M_Energy_VA_SF = 138,
	/// Accumulated reactive energy imported in quadrant 1, all phases (varh)
	M_Import_VARh_Q1 = 139,
	/// Phase A accumulated reactive energy imported in quadrant 1 (varh)
	M_Import_VARh_Q1A = 141,
	/// Phase B accumulated reactive energy imported in quadrant 1 (varh)
	M_Import_VARh_Q1B = 143,
	/// Phase C accumulated reactive energy imported in quadrant 1 (varh)
	M_Import_VARh_Q1C = 145,
	/// Accumulated reactive energy imported in quadrant 2, all phases (varh)
	M_Import_VARh_Q2 = 147,
	/// Phase A accumulated reactive energy imported in quadrant 2 (varh)
	M_Import_VARh_Q2A = 149,
	/// Phase B accumulated reactive energy imported in quadrant 2 (varh)
	M_Import_VARh_Q2B = 151,
	/// Phase C accumulated reactive energy imported in quadrant 2 (varh)
	M_Import_VARh_Q2C = 153,
	/// Accumulated reactive energy exported in quadrant 3, all phases (varh)
	M_Export_VARh_Q3 = 155,
	/// Phase A accumulated reactive energy exported in quadrant 3 (varh)
	M_Export_VARh_Q3A = 157,
	/// Phase B accumulated reactive energy exported in quadrant 3 (varh)
	M_Export_VARh_Q3B = 159,
	/// Phase C accumulated reactive energy exported in quadrant 3 (varh)
	M_Export_VARh_Q3C = 161,
	/// Accumulated reactive energy exported in quadrant 4, all phases (varh)
	M_Export_VARh_Q4 = 163,
	/// Phase A accumulated reactive energy exported in quadrant 4 (varh)
	M_Export_VARh_Q4A = 165,
	/// Phase B accumulated reactive energy exported in quadrant 4 (varh)
	M_Export_VARh_Q4B = 167,
	/// Phase C accumulated reactive energy exported in quadrant 4 (varh)
	M_Export_VARh_Q4C = 169,
	/// Reactive energy scale factor for all phases and quadrants
	M_Energy_VAR_SF = 171,
	/// Meter event flags (bitfield32, 2 registers)
	M_Events = 172,
}

impl Register for MeterReg {
	#[inline(always)]
	fn address(&self) -> u16 {
		*self as u16
	}

	fn size(&self) -> u16 {
		match self {
			MeterReg::C_Manufacturer | MeterReg::C_Model | MeterReg::C_SerialNumber => 16,
			MeterReg::C_Option | MeterReg::C_Version => 8,
			MeterReg::M_Exported
			| MeterReg::M_Exported_A
			| MeterReg::M_Exported_B
			| MeterReg::M_Exported_C
			| MeterReg::M_Imported
			| MeterReg::M_Imported_A
			| MeterReg::M_Imported_B
			| MeterReg::M_Imported_C
			| MeterReg::M_Exported_VA
			| MeterReg::M_Exported_VA_A
			| MeterReg::M_Exported_VA_B
			| MeterReg::M_Exported_VA_C
			| MeterReg::M_Imported_VA
			| MeterReg::M_Imported_VA_A
			| MeterReg::M_Imported_VA_B
			| MeterReg::M_Imported_VA_C
			| MeterReg::M_Import_VARh_Q1
			| MeterReg::M_Import_VARh_Q1A
			| MeterReg::M_Import_VARh_Q1B
			| MeterReg::M_Import_VARh_Q1C
			| MeterReg::M_Import_VARh_Q2
			| MeterReg::M_Import_VARh_Q2A
			| MeterReg::M_Import_VARh_Q2B
			| MeterReg::M_Import_VARh_Q2C
			| MeterReg::M_Export_VARh_Q3
			| MeterReg::M_Export_VARh_Q3A
			| MeterReg::M_Export_VARh_Q3B
			| MeterReg::M_Export_VARh_Q3C
			| MeterReg::M_Export_VARh_Q4
			| MeterReg::M_Export_VARh_Q4A
			| MeterReg::M_Export_VARh_Q4B
			| MeterReg::M_Export_VARh_Q4C
			| MeterReg::M_Events => 2,
			MeterReg::C_DeviceAddress
			| MeterReg::M_AC_Current
			| MeterReg::M_AC_Current_A
			| MeterReg::M_AC_Current_B
			| MeterReg::M_AC_Current_C
			| MeterReg::M_AC_Current_SF
			| MeterReg::M_AC_Voltage_LN
			| MeterReg::M_AC_Voltage_AN
			| MeterReg::M_AC_Voltage_BN
			| MeterReg::M_AC_Voltage_CN
			| MeterReg::M_AC_Voltage_LL
			| MeterReg::M_AC_Voltage_AB
			| MeterReg::M_AC_Voltage_BC
			| MeterReg::M_AC_Voltage_CA
			| MeterReg::M_AC_Voltage_SF
			| MeterReg::M_AC_Freq
			| MeterReg::M_AC_Freq_SF
			| MeterReg::M_AC_Power
			| MeterReg::M_AC_Power_A
			| MeterReg::M_AC_Power_B
			| MeterReg::M_AC_Power_C
			| MeterReg::M_AC_Power_SF
			| MeterReg::M_AC_VA
			| MeterReg::M_AC_VA_A
			| MeterReg::M_AC_VA_B
			| MeterReg::M_AC_VA_C
			| MeterReg::M_AC_VA_SF
			| MeterReg::M_AC_VAR
			| MeterReg::M_AC_VAR_A
			| MeterReg::M_AC_VAR_B
			| MeterReg::M_AC_VAR_C
			| MeterReg::M_AC_VAR_SF
			| MeterReg::M_AC_PF
			| MeterReg::M_AC_PF_A
			| MeterReg::M_AC_PF_B
			| MeterReg::M_AC_PF_C
			| MeterReg::M_AC_PF_SF
			| MeterReg::M_Energy_W_SF
			| MeterReg::M_Energy_VA_SF
			| MeterReg::M_Energy_VAR_SF => 1,
		}
	}
}
