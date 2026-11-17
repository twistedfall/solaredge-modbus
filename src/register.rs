use modbus::Client;

use crate::error::Error;

pub trait Register {
	fn address(&self) -> u16;
	fn size(&self) -> u16;

	/// Reads this register relative to `base`; use zero for absolute addresses
	#[inline(always)]
	fn read(&self, client: &mut impl Client, base: u16) -> modbus::Result<Vec<u16>> {
		client.read_holding_registers(base + self.address(), self.size())
	}

	/// Reads scale and the register in one call if they are adjacent
	///
	/// Register addresses are relative to `base`; use zero for absolute addresses.
	///
	/// This is an optimization to reduce the number of Modbus calls. If the register and scale are not adjacent, it falls back to reading them separately.
	#[inline(always)]
	fn read_with_scale(
		&self,
		client: &mut impl Client,
		base: u16,
		scale_register: impl Register,
	) -> modbus::Result<(Vec<u16>, i16)> {
		let reg_addr = base + self.address();
		let reg_size = self.size();
		let sf_addr = base + scale_register.address();
		if reg_addr + reg_size == sf_addr {
			let mut combined = client.read_holding_registers(reg_addr, reg_size + 1)?;
			let sf = combined.pop().unwrap() as i16;
			Ok((combined, sf))
		} else if sf_addr + 1 == reg_addr {
			let mut combined = client.read_holding_registers(sf_addr, 1 + reg_size)?;
			let sf = combined.remove(0) as i16;
			Ok((combined, sf))
		} else {
			let data = client.read_holding_registers(reg_addr, reg_size)?;
			let sf = client.read_holding_registers(sf_addr, 1)?[0] as i16;
			Ok((data, sf))
		}
	}
}

pub trait RegisterResponse {
	fn string(&self) -> Result<String, Error>;
	fn u16(&self) -> Result<u16, Error>;
	fn i16(&self) -> Result<i16, Error>;
	fn u32(&self) -> Result<u32, Error>;
	fn acc32(&self) -> u32;
	fn u64(&self) -> Result<u64, Error>;
}

impl RegisterResponse for [u16] {
	fn string(&self) -> Result<String, Error> {
		if self.iter().all(|&word| word == 0) {
			return Err(Error::NotImplemented);
		}
		let bytes = self.iter().flat_map(|s| s.to_be_bytes()).take_while(|&b| b != 0).collect();
		String::from_utf8(bytes).map_err(|error| Error::InvalidString(error.utf8_error()))
	}

	fn u16(&self) -> Result<u16, Error> {
		match self[0] {
			u16::MAX => Err(Error::NotImplemented),
			value => Ok(value),
		}
	}

	fn i16(&self) -> Result<i16, Error> {
		match self[0] as i16 {
			i16::MIN => Err(Error::NotImplemented),
			value => Ok(value),
		}
	}

	fn u32(&self) -> Result<u32, Error> {
		match self.acc32() {
			u32::MAX => Err(Error::NotImplemented),
			value => Ok(value),
		}
	}

	fn acc32(&self) -> u32 {
		// Accumulators permit the full u32 range, including 0 and u32::MAX.
		((self[0] as u32) << 16) | self[1] as u32
	}

	fn u64(&self) -> Result<u64, Error> {
		let value = ((self[0] as u64) << 48) | ((self[1] as u64) << 32) | ((self[2] as u64) << 16) | self[3] as u64;
		if value == u64::MAX {
			Err(Error::NotImplemented)
		} else {
			Ok(value)
		}
	}
}

pub trait Scaled {
	fn scaled(self, scale: i16) -> Result<f64, Error>;
}

impl<T: Into<f64>> Scaled for T {
	fn scaled(self, scale: i16) -> Result<f64, Error> {
		let scale = decode_scale(scale)?;
		Ok(self.into() * 10f64.powi(i32::from(scale)))
	}
}

fn decode_scale(scale: i16) -> Result<i8, Error> {
	match scale {
		i16::MIN => Err(Error::NotImplemented),
		-10..=10 => Ok(scale as i8),
		_ => Err(Error::InvalidScaleFactor(scale)),
	}
}

/// An exact energy counter representing `value × 10^scale` in the getter's units
///
/// Read [`Self::value`] and [`Self::scale`] to preserve the original counter, or use
/// [`Self::exact`] for a checked integer conversion and [`Self::as_f64`] for an
/// approximate floating-point value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnergyCounter {
	/// The unscaled integer counter
	pub value: u64,
	/// The signed decimal exponent applied to the counter. Device readings use −10 through +10.
	pub scale: i8,
}

impl EnergyCounter {
	pub(crate) fn new(value: u64, scale: i16) -> Result<Self, Error> {
		let scale = decode_scale(scale)?;
		Ok(Self { value, scale })
	}

	/// Converts the counter to an exact integer value
	///
	/// Returns `None` if the scaled value has a fractional part or exceeds `u64::MAX`.
	pub fn exact(&self) -> Option<u64> {
		if self.value == 0 {
			return Some(0);
		}
		let factor = 10u64.checked_pow(u32::from(self.scale.unsigned_abs()))?;
		if self.scale < 0 {
			self.value.is_multiple_of(factor).then_some(self.value / factor)
		} else {
			self.value.checked_mul(factor)
		}
	}

	/// Converts the counter to an approximate floating-point value
	///
	/// Integers above 2^53 and decimal fractions may lose precision.
	pub fn as_f64(&self) -> f64 {
		self.value as f64 * 10f64.powi(i32::from(self.scale))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn strings_decode_utf8_and_distinguish_empty_from_unavailable() {
		assert_eq!([0x41c3, 0xa900, 0xffff].string().unwrap(), "Aé");
		assert_eq!([0xe4b8, 0xad00].string().unwrap(), "中");
		assert_eq!([0x5375, 0x6e53].string().unwrap(), "SunS");
		assert_eq!([0x0080, 0].string().unwrap(), "");
		assert!(matches!([0, 0].string(), Err(Error::NotImplemented)));
		assert!(matches!([0xff00].string(), Err(Error::InvalidString(_))));
	}

	#[test]
	fn numeric_decoding_rejects_only_the_type_specific_sentinel() {
		assert!(matches!([0xffff].u16(), Err(Error::NotImplemented)));
		assert_eq!([0x8000].u16().unwrap(), 32768);
		assert_eq!([0xfffe].u16().unwrap(), 65534);
		assert!(matches!([0x8000].i16(), Err(Error::NotImplemented)));
		assert_eq!([0x8001].i16().unwrap(), -32767);
		assert_eq!([0xffff].i16().unwrap(), -1);
		assert!(matches!([0xffff, 0xffff].u32(), Err(Error::NotImplemented)));
		assert_eq!([0xffff, 0xfffe].u32().unwrap(), u32::MAX - 1);
		assert_eq!([0, 0].acc32(), 0);
		assert_eq!([0xffff, 0xffff].acc32(), u32::MAX);
	}

	#[test]
	fn scaling_rejects_unavailable_scale_and_preserves_signed_scales() {
		assert!(matches!(1u16.scaled(i16::MIN), Err(Error::NotImplemented)));
		assert!(matches!((-1i16).scaled(i16::MIN), Err(Error::NotImplemented)));
		assert!(matches!(0u32.scaled(i16::MIN), Err(Error::NotImplemented)));
		assert_eq!(123u16.scaled(-1).unwrap(), 12.3);
		assert_eq!((-123i16).scaled(-1).unwrap(), -12.3);
		assert_eq!(123u32.scaled(2).unwrap(), 12300.0);
		assert_eq!(1u16.scaled(-10).unwrap(), 1e-10);
		assert_eq!(1u16.scaled(10).unwrap(), 1e10);
		assert!(matches!(1u16.scaled(11), Err(Error::InvalidScaleFactor(11))));
	}

	#[test]
	fn conversion_applies_signed_decimal_scales() {
		assert_eq!(EnergyCounter { value: 0, scale: 0 }.as_f64(), 0.0);
		assert_eq!(EnergyCounter { value: 123, scale: 0 }.as_f64(), 123.0);
		assert_eq!(EnergyCounter { value: 123, scale: -1 }.as_f64(), 12.3);
		assert_eq!(EnergyCounter { value: 123, scale: 2 }.as_f64(), 12300.0);
	}

	#[test]
	fn conversion_is_explicitly_lossy_for_large_counters() {
		let counter = EnergyCounter {
			value: (1u64 << 53) + 1,
			scale: 0,
		};
		assert_eq!(counter.value, 9_007_199_254_740_993);
		assert_eq!(counter.as_f64(), 9_007_199_254_740_992.0);
	}

	#[test]
	fn exact_conversion_preserves_large_integers_and_checks_overflow() {
		let cases = [
			(0, 0, Some(0)),
			(123, 2, Some(12300)),
			(9_007_199_254_740_993, 0, Some(9_007_199_254_740_993)),
			(u64::MAX, 0, Some(u64::MAX)),
			(u64::MAX / 10, 1, Some(18_446_744_073_709_551_610)),
			(u64::MAX / 10 + 1, 1, None),
			(1, 19, Some(10_000_000_000_000_000_000)),
			(1, 20, None),
			(1, i8::MAX, None),
			(0, i8::MAX, Some(0)),
		];
		for (value, scale, expected) in cases {
			let counter = EnergyCounter { value, scale };
			assert_eq!(counter.exact(), expected, "{counter:?}");
		}
	}

	#[test]
	fn exact_conversion_accepts_negative_scales_only_for_integral_results() {
		let cases = [
			(10, -1, Some(1)),
			(12300, -2, Some(123)),
			(12300, -3, None),
			(123, -1, None),
			(90_071_992_547_409_930, -1, Some(9_007_199_254_740_993)),
			(10_000_000_000_000_000_000, -19, Some(1)),
			(u64::MAX, -20, None),
			(1, i8::MIN, None),
			(0, -1, Some(0)),
			(0, i8::MIN, Some(0)),
		];
		for (value, scale, expected) in cases {
			let counter = EnergyCounter { value, scale };
			assert_eq!(counter.exact(), expected, "{counter:?}");
		}
	}
}
