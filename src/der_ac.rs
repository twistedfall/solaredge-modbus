use crate::error::Error;
use crate::register::{EnergyCounter, Register, RegisterResponse, Scaled};
use crate::tcp_client::PhaseCount;
use crate::transport::Connection;

/// Client for SunSpec model 701 (DER AC Measurement) found at a SolarEdge slot address
///
/// Register layout: [SunSpec model 701].
///
/// Obtain this client through [`crate::Slot::open`] or [`crate::TcpClient::open_slot`].
///
/// Unavailable measurements or scale factors return [`Error::NotImplemented`].
/// Energy getters return [`EnergyCounter`] to preserve the exact integer and scale.
///
/// [SunSpec model 701]: https://github.com/sunspec/models/blob/master/json/model_701.json
pub struct DerAcClient<'a> {
	client: Connection<'a>,
	base: u16,
}

impl<'a> DerAcClient<'a> {
	/// The DER's AC wiring type (single-phase, split-phase or three-phase)
	pub fn ac_type(&mut self) -> Result<PhaseCount, Error> {
		match DerAcReg::ACType.read(&mut *self.client, self.base)?.u16()? {
			0 => Ok(PhaseCount::SinglePhase),
			1 => Ok(PhaseCount::SplitPhase),
			2 => Ok(PhaseCount::ThreePhase),
			value => Err(Error::InvalidPhaseCountValue(value)),
		}
	}

	// --- Status ---

	/// DER operating state: 0 = off, 1 = on
	pub fn state(&mut self) -> Result<u16, Error> {
		DerAcReg::St.read(&mut *self.client, self.base)?.u16()
	}

	/// Inverter state: 0 = off, 1 = sleeping, 2 = starting, 3 = running,
	/// 4 = throttled, 5 = shutting down, 6 = fault, 7 = standby.
	pub fn inverter_state(&mut self) -> Result<u16, Error> {
		DerAcReg::InvSt.read(&mut *self.client, self.base)?.u16()
	}

	/// Grid connection state: 0 = disconnected, 1 = connected
	pub fn connection_status(&mut self) -> Result<u16, Error> {
		DerAcReg::ConnSt.read(&mut *self.client, self.base)?.u16()
	}

	/// Active DER alarms (bitmask)
	pub fn alarms(&mut self) -> Result<u32, Error> {
		DerAcReg::Alrm.read(&mut *self.client, self.base)?.u32()
	}

	/// Operational characteristics (bitmask):
	/// bit 0 = grid following, bit 1 = grid forming, bit 2 = PV output clipped.
	pub fn der_mode(&mut self) -> Result<u32, Error> {
		DerAcReg::DERMode.read(&mut *self.client, self.base)?.u32()
	}

	/// Throttling as a percentage of maximum active power
	pub fn throttle_pct(&mut self) -> Result<u16, Error> {
		DerAcReg::ThrotPct.read(&mut *self.client, self.base)?.u16()
	}

	/// Active throttling sources (bitmask)
	pub fn throttle_source(&mut self) -> Result<u32, Error> {
		DerAcReg::ThrotSrc.read(&mut *self.client, self.base)?.u32()
	}

	/// Manufacturer alarm text (up to 64 characters), valid when bit 16 of [`Self::alarms`] is set
	pub fn alarm_info(&mut self) -> Result<String, Error> {
		DerAcReg::MnAlrmInfo.read(&mut *self.client, self.base)?.string()
	}

	// --- AC totals ---

	/// Total active power (W); positive for generation, negative for absorption
	pub fn ac_power(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::W.read_with_scale(&mut *self.client, self.base, DerAcReg::W_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Total apparent power (VA)
	pub fn ac_va(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VA.read_with_scale(&mut *self.client, self.base, DerAcReg::VA_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Total reactive power (var)
	pub fn ac_var(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::Var.read_with_scale(&mut *self.client, self.base, DerAcReg::Var_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Power factor (dimensionless); its sign follows active power
	pub fn ac_power_factor(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::PF.read_with_scale(&mut *self.client, self.base, DerAcReg::PF_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Total AC current (A)
	pub fn ac_current(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::A.read_with_scale(&mut *self.client, self.base, DerAcReg::A_SF)?;
		val.i16()?.scaled(scale)
	}

	/// AC line-to-line voltage averaged over active phases (V)
	pub fn ac_voltage_ll(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::Llv.read_with_scale(&mut *self.client, self.base, DerAcReg::V_SF)?;
		val.u16()?.scaled(scale)
	}

	/// AC line-to-neutral voltage averaged over active phases (V)
	pub fn ac_voltage_ln(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::Lnv.read_with_scale(&mut *self.client, self.base, DerAcReg::V_SF)?;
		val.u16()?.scaled(scale)
	}

	/// AC frequency (Hz)
	pub fn ac_frequency(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::Hz.read_with_scale(&mut *self.client, self.base, DerAcReg::Hz_SF)?;
		val.u32()?.scaled(scale)
	}

	// --- Energy totals ---

	/// Accumulated active energy injected, quadrants 1 and 4 (Wh)
	pub fn total_wh_injected(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotWhInj.read_with_scale(&mut *self.client, self.base, DerAcReg::TotWh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// Accumulated active energy absorbed, quadrants 2 and 3 (Wh)
	pub fn total_wh_absorbed(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotWhAbs.read_with_scale(&mut *self.client, self.base, DerAcReg::TotWh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// Accumulated reactive energy injected, quadrants 1 and 2 (varh)
	pub fn total_varh_injected(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotVarhInj.read_with_scale(&mut *self.client, self.base, DerAcReg::TotVarh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// Accumulated reactive energy absorbed, quadrants 3 and 4 (varh)
	pub fn total_varh_absorbed(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotVarhAbs.read_with_scale(&mut *self.client, self.base, DerAcReg::TotVarh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	// --- Temperatures ---

	/// Ambient temperature (degrees C)
	pub fn temp_ambient(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::TmpAmb.read_with_scale(&mut *self.client, self.base, DerAcReg::Tmp_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Cabinet temperature (degrees C)
	pub fn temp_cabinet(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::TmpCab.read_with_scale(&mut *self.client, self.base, DerAcReg::Tmp_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Heat sink temperature (degrees C)
	pub fn temp_heatsink(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::TmpSnk.read_with_scale(&mut *self.client, self.base, DerAcReg::Tmp_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Transformer temperature (degrees C)
	pub fn temp_transformer(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::TmpTrns.read_with_scale(&mut *self.client, self.base, DerAcReg::Tmp_SF)?;
		val.i16()?.scaled(scale)
	}

	/// IGBT/MOSFET switching device temperature (degrees C)
	pub fn temp_switch(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::TmpSw.read_with_scale(&mut *self.client, self.base, DerAcReg::Tmp_SF)?;
		val.i16()?.scaled(scale)
	}

	/// Other temperature (degrees C)
	pub fn temp_other(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::TmpOt.read_with_scale(&mut *self.client, self.base, DerAcReg::Tmp_SF)?;
		val.i16()?.scaled(scale)
	}

	// --- Per-phase L1 ---

	/// L1 active power (W)
	pub fn ac_power_l1(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::WL1.read_with_scale(&mut *self.client, self.base, DerAcReg::W_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L1 apparent power (VA)
	pub fn ac_va_l1(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VAL1.read_with_scale(&mut *self.client, self.base, DerAcReg::VA_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L1 reactive power (var)
	pub fn ac_var_l1(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VarL1.read_with_scale(&mut *self.client, self.base, DerAcReg::Var_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L1 power factor (dimensionless)
	pub fn ac_power_factor_l1(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::PFL1.read_with_scale(&mut *self.client, self.base, DerAcReg::PF_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L1 AC current (A)
	pub fn ac_current_l1(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::AL1.read_with_scale(&mut *self.client, self.base, DerAcReg::A_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L1-L2 line-to-line voltage (V)
	pub fn ac_voltage_l1_l2(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VL1L2.read_with_scale(&mut *self.client, self.base, DerAcReg::V_SF)?;
		val.u16()?.scaled(scale)
	}

	/// L1-N line-to-neutral voltage (V)
	pub fn ac_voltage_l1(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VL1N.read_with_scale(&mut *self.client, self.base, DerAcReg::V_SF)?;
		val.u16()?.scaled(scale)
	}

	/// L1 accumulated active energy injected (Wh)
	pub fn total_wh_injected_l1(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotWhInjL1.read_with_scale(&mut *self.client, self.base, DerAcReg::TotWh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// L1 accumulated active energy absorbed (Wh)
	pub fn total_wh_absorbed_l1(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotWhAbsL1.read_with_scale(&mut *self.client, self.base, DerAcReg::TotWh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// L1 accumulated reactive energy injected (varh)
	pub fn total_varh_injected_l1(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotVarhInjL1.read_with_scale(&mut *self.client, self.base, DerAcReg::TotVarh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// L1 accumulated reactive energy absorbed (varh)
	pub fn total_varh_absorbed_l1(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotVarhAbsL1.read_with_scale(&mut *self.client, self.base, DerAcReg::TotVarh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	// --- Per-phase L2 ---

	/// L2 active power (W)
	pub fn ac_power_l2(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::WL2.read_with_scale(&mut *self.client, self.base, DerAcReg::W_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L2 apparent power (VA)
	pub fn ac_va_l2(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VAL2.read_with_scale(&mut *self.client, self.base, DerAcReg::VA_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L2 reactive power (var)
	pub fn ac_var_l2(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VarL2.read_with_scale(&mut *self.client, self.base, DerAcReg::Var_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L2 power factor (dimensionless)
	pub fn ac_power_factor_l2(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::PFL2.read_with_scale(&mut *self.client, self.base, DerAcReg::PF_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L2 AC current (A)
	pub fn ac_current_l2(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::AL2.read_with_scale(&mut *self.client, self.base, DerAcReg::A_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L2-L3 line-to-line voltage (V)
	pub fn ac_voltage_l2_l3(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VL2L3.read_with_scale(&mut *self.client, self.base, DerAcReg::V_SF)?;
		val.u16()?.scaled(scale)
	}

	/// L2-N line-to-neutral voltage (V)
	pub fn ac_voltage_l2(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VL2N.read_with_scale(&mut *self.client, self.base, DerAcReg::V_SF)?;
		val.u16()?.scaled(scale)
	}

	/// L2 accumulated active energy injected (Wh)
	pub fn total_wh_injected_l2(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotWhInjL2.read_with_scale(&mut *self.client, self.base, DerAcReg::TotWh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// L2 accumulated active energy absorbed (Wh)
	pub fn total_wh_absorbed_l2(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotWhAbsL2.read_with_scale(&mut *self.client, self.base, DerAcReg::TotWh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// L2 accumulated reactive energy injected (varh)
	pub fn total_varh_injected_l2(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotVarhInjL2.read_with_scale(&mut *self.client, self.base, DerAcReg::TotVarh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// L2 accumulated reactive energy absorbed (varh)
	pub fn total_varh_absorbed_l2(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotVarhAbsL2.read_with_scale(&mut *self.client, self.base, DerAcReg::TotVarh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	// --- Per-phase L3 ---

	/// L3 active power (W)
	pub fn ac_power_l3(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::WL3.read_with_scale(&mut *self.client, self.base, DerAcReg::W_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L3 apparent power (VA)
	pub fn ac_va_l3(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VAL3.read_with_scale(&mut *self.client, self.base, DerAcReg::VA_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L3 reactive power (var)
	pub fn ac_var_l3(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VarL3.read_with_scale(&mut *self.client, self.base, DerAcReg::Var_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L3 power factor (dimensionless)
	pub fn ac_power_factor_l3(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::PFL3.read_with_scale(&mut *self.client, self.base, DerAcReg::PF_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L3 AC current (A)
	pub fn ac_current_l3(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::AL3.read_with_scale(&mut *self.client, self.base, DerAcReg::A_SF)?;
		val.i16()?.scaled(scale)
	}

	/// L3-L1 line-to-line voltage (V)
	pub fn ac_voltage_l3_l1(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VL3L1.read_with_scale(&mut *self.client, self.base, DerAcReg::V_SF)?;
		val.u16()?.scaled(scale)
	}

	/// L3-N line-to-neutral voltage (V)
	pub fn ac_voltage_l3(&mut self) -> Result<f64, Error> {
		let (val, scale) = DerAcReg::VL3N.read_with_scale(&mut *self.client, self.base, DerAcReg::V_SF)?;
		val.u16()?.scaled(scale)
	}

	/// L3 accumulated active energy injected (Wh)
	pub fn total_wh_injected_l3(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotWhInjL3.read_with_scale(&mut *self.client, self.base, DerAcReg::TotWh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// L3 accumulated active energy absorbed (Wh)
	pub fn total_wh_absorbed_l3(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotWhAbsL3.read_with_scale(&mut *self.client, self.base, DerAcReg::TotWh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// L3 accumulated reactive energy injected (varh)
	pub fn total_varh_injected_l3(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotVarhInjL3.read_with_scale(&mut *self.client, self.base, DerAcReg::TotVarh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	/// L3 accumulated reactive energy absorbed (varh)
	pub fn total_varh_absorbed_l3(&mut self) -> Result<EnergyCounter, Error> {
		let (val, scale) = DerAcReg::TotVarhAbsL3.read_with_scale(&mut *self.client, self.base, DerAcReg::TotVarh_SF)?;
		EnergyCounter::new(val.u64()?, scale)
	}

	pub(crate) fn from_connection(client: Connection<'a>, base: u16) -> Self {
		Self { client, base }
	}
}

/// Register offsets from the slot's model 701 header
///
/// DID=701 is at offset 0, Length=153 at offset 1, and ACType at offset 2.
/// Measurements use `raw × 10^SF` with the corresponding signed scale factor.
/// Power, power factor, current and temperature are signed; voltages are unsigned.
#[derive(Debug, Clone, Copy)]
#[allow(non_camel_case_types)]
enum DerAcReg {
	ACType = 2,
	/// DER operating state: 0 = off, 1 = on
	St = 3,
	/// Inverter state: 0 = off, 1 = sleeping, 2 = starting, 3 = running,
	/// 4 = throttled, 5 = shutting down, 6 = fault, 7 = standby.
	InvSt = 4,
	/// Grid connection state: 0 = disconnected, 1 = connected
	ConnSt = 5,
	/// Active DER alarms (bitfield32, 2 registers)
	Alrm = 6,
	/// Operational characteristics (bitfield32, 2 registers):
	/// bit 0 = grid following, bit 1 = grid forming, bit 2 = PV output clipped.
	DERMode = 8,
	/// Total active power (W); positive for generation, negative for absorption
	W = 10,
	/// Total apparent power (VA)
	VA = 11,
	/// Total reactive power (var)
	Var = 12,
	/// Power factor (dimensionless); its sign follows active power
	PF = 13,
	/// Total AC current (A)
	A = 14,
	/// AC line-to-line voltage averaged over active phases (V)
	Llv = 15,
	/// AC line-to-neutral voltage averaged over active phases (V)
	Lnv = 16,
	/// AC frequency (Hz; uint32, 2 registers)
	Hz = 17,
	/// Accumulated active energy injected, quadrants 1 and 4 (Wh; uint64, 4 registers)
	TotWhInj = 19,
	/// Accumulated active energy absorbed, quadrants 2 and 3 (Wh; uint64, 4 registers)
	TotWhAbs = 23,
	/// Accumulated reactive energy injected, quadrants 1 and 2 (varh; uint64, 4 registers)
	TotVarhInj = 27,
	/// Accumulated reactive energy absorbed, quadrants 3 and 4 (varh; uint64, 4 registers)
	TotVarhAbs = 31,
	/// Ambient temperature (degrees C)
	TmpAmb = 35,
	/// Cabinet temperature (degrees C)
	TmpCab = 36,
	/// Heat sink temperature (degrees C)
	TmpSnk = 37,
	/// Transformer temperature (degrees C)
	TmpTrns = 38,
	/// IGBT/MOSFET switching device temperature (degrees C)
	TmpSw = 39,
	/// Other temperature (degrees C)
	TmpOt = 40,
	/// L1 active power (W)
	WL1 = 41,
	/// L1 apparent power (VA)
	VAL1 = 42,
	/// L1 reactive power (var)
	VarL1 = 43,
	/// L1 power factor (dimensionless)
	PFL1 = 44,
	/// L1 AC current (A)
	AL1 = 45,
	/// L1-L2 line-to-line voltage (V)
	VL1L2 = 46,
	/// L1-N line-to-neutral voltage (V); SunSpec point VL1
	VL1N = 47,
	/// L1 accumulated active energy injected (Wh; uint64, 4 registers)
	TotWhInjL1 = 48,
	/// L1 accumulated active energy absorbed (Wh; uint64, 4 registers)
	TotWhAbsL1 = 52,
	/// L1 accumulated reactive energy injected (varh; uint64, 4 registers)
	TotVarhInjL1 = 56,
	/// L1 accumulated reactive energy absorbed (varh; uint64, 4 registers)
	TotVarhAbsL1 = 60,
	/// L2 active power (W)
	WL2 = 64,
	/// L2 apparent power (VA)
	VAL2 = 65,
	/// L2 reactive power (var)
	VarL2 = 66,
	/// L2 power factor (dimensionless)
	PFL2 = 67,
	/// L2 AC current (A)
	AL2 = 68,
	/// L2-L3 line-to-line voltage (V)
	VL2L3 = 69,
	/// L2-N line-to-neutral voltage (V); SunSpec point VL2
	VL2N = 70,
	/// L2 accumulated active energy injected (Wh; uint64, 4 registers)
	TotWhInjL2 = 71,
	/// L2 accumulated active energy absorbed (Wh; uint64, 4 registers)
	TotWhAbsL2 = 75,
	/// L2 accumulated reactive energy injected (varh; uint64, 4 registers)
	TotVarhInjL2 = 79,
	/// L2 accumulated reactive energy absorbed (varh; uint64, 4 registers)
	TotVarhAbsL2 = 83,
	/// L3 active power (W)
	WL3 = 87,
	/// L3 apparent power (VA)
	VAL3 = 88,
	/// L3 reactive power (var)
	VarL3 = 89,
	/// L3 power factor (dimensionless)
	PFL3 = 90,
	/// L3 AC current (A)
	AL3 = 91,
	/// L3-L1 line-to-line voltage (V)
	VL3L1 = 92,
	/// L3-N line-to-neutral voltage (V); SunSpec point VL3
	VL3N = 93,
	/// L3 accumulated active energy injected (Wh; uint64, 4 registers)
	TotWhInjL3 = 94,
	/// L3 accumulated active energy absorbed (Wh; uint64, 4 registers)
	TotWhAbsL3 = 98,
	/// L3 accumulated reactive energy injected (varh; uint64, 4 registers)
	TotVarhInjL3 = 102,
	/// L3 accumulated reactive energy absorbed (varh; uint64, 4 registers)
	TotVarhAbsL3 = 106,
	/// Throttling as a percentage of maximum active power (uint16, no scale factor)
	ThrotPct = 110,
	/// Active throttling sources (bitfield32, 2 registers)
	ThrotSrc = 111,
	/// AC current scale factor for the total and all phases
	A_SF = 113,
	/// AC voltage scale factor for all line-to-line and line-to-neutral values
	V_SF = 114,
	/// AC frequency scale factor
	Hz_SF = 115,
	/// Active power scale factor for the total and all phases
	W_SF = 116,
	/// Power factor scale factor for the total and all phases
	PF_SF = 117,
	/// Apparent power scale factor for the total and all phases
	VA_SF = 118,
	/// Reactive power scale factor for the total and all phases
	Var_SF = 119,
	/// Active energy scale factor for all injected and absorbed counters
	TotWh_SF = 120,
	/// Reactive energy scale factor for all injected and absorbed counters
	TotVarh_SF = 121,
	/// Temperature scale factor for all temperature measurements
	Tmp_SF = 122,
	/// Manufacturer alarm text (64 characters, 32 registers), valid when Alrm bit 16 is set
	MnAlrmInfo = 123,
}

impl Register for DerAcReg {
	#[inline(always)]
	fn address(&self) -> u16 {
		*self as u16
	}

	fn size(&self) -> u16 {
		match self {
			DerAcReg::MnAlrmInfo => 32,
			DerAcReg::TotWhInj
			| DerAcReg::TotWhAbs
			| DerAcReg::TotVarhInj
			| DerAcReg::TotVarhAbs
			| DerAcReg::TotWhInjL1
			| DerAcReg::TotWhAbsL1
			| DerAcReg::TotVarhInjL1
			| DerAcReg::TotVarhAbsL1
			| DerAcReg::TotWhInjL2
			| DerAcReg::TotWhAbsL2
			| DerAcReg::TotVarhInjL2
			| DerAcReg::TotVarhAbsL2
			| DerAcReg::TotWhInjL3
			| DerAcReg::TotWhAbsL3
			| DerAcReg::TotVarhInjL3
			| DerAcReg::TotVarhAbsL3 => 4,
			DerAcReg::Alrm | DerAcReg::DERMode | DerAcReg::Hz | DerAcReg::ThrotSrc => 2,
			DerAcReg::ACType
			| DerAcReg::St
			| DerAcReg::InvSt
			| DerAcReg::ConnSt
			| DerAcReg::W
			| DerAcReg::VA
			| DerAcReg::Var
			| DerAcReg::PF
			| DerAcReg::A
			| DerAcReg::Llv
			| DerAcReg::Lnv
			| DerAcReg::TmpAmb
			| DerAcReg::TmpCab
			| DerAcReg::TmpSnk
			| DerAcReg::TmpTrns
			| DerAcReg::TmpSw
			| DerAcReg::TmpOt
			| DerAcReg::WL1
			| DerAcReg::VAL1
			| DerAcReg::VarL1
			| DerAcReg::PFL1
			| DerAcReg::AL1
			| DerAcReg::VL1L2
			| DerAcReg::VL1N
			| DerAcReg::WL2
			| DerAcReg::VAL2
			| DerAcReg::VarL2
			| DerAcReg::PFL2
			| DerAcReg::AL2
			| DerAcReg::VL2L3
			| DerAcReg::VL2N
			| DerAcReg::WL3
			| DerAcReg::VAL3
			| DerAcReg::VarL3
			| DerAcReg::PFL3
			| DerAcReg::AL3
			| DerAcReg::VL3L1
			| DerAcReg::VL3N
			| DerAcReg::ThrotPct
			| DerAcReg::A_SF
			| DerAcReg::V_SF
			| DerAcReg::Hz_SF
			| DerAcReg::W_SF
			| DerAcReg::PF_SF
			| DerAcReg::VA_SF
			| DerAcReg::Var_SF
			| DerAcReg::TotWh_SF
			| DerAcReg::TotVarh_SF
			| DerAcReg::Tmp_SF => 1,
		}
	}
}
