use std::fmt;
use std::str::Utf8Error;

#[derive(Debug)]
pub enum Error {
	/// The device reports that the requested register value or its scale factor is not implemented
	NotImplemented,
	/// A SunSpec string contains invalid UTF-8 before its terminator
	InvalidString(Utf8Error),
	/// A SunSpec scale factor is outside the supported range −10 through +10
	InvalidScaleFactor(i16),
	/// The slot contains an unsupported SunSpec model
	UnsupportedSlotModel(u16),
	/// A model's register count does not match its supported layout
	InvalidModelLength {
		model_id: u16,
		length: u16,
	},
	InvalidPhaseCountValue(u16),
	/// The reported Synergy unit count disagrees with the extension length
	InvalidSynergyUnitCount(u16),
	Modbus(modbus::Error),
	Io(std::io::Error),
	#[cfg(feature = "discover")]
	Mdns(mdns_sd::Error),
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		match self {
			Self::NotImplemented => write!(f, "Register value is not implemented"),
			Self::InvalidString(error) => write!(f, "Invalid UTF-8 in SunSpec string: {error}"),
			Self::InvalidScaleFactor(scale) => write!(f, "Invalid SunSpec scale factor: {scale}"),
			Self::UnsupportedSlotModel(model_id) => write!(f, "Unsupported slot model: {model_id}"),
			Self::InvalidModelLength { model_id, length } => write!(f, "Invalid length {length} for model {model_id}"),
			Self::Modbus(e) => write!(f, "Modbus error: {e}"),
			Self::Io(e) => write!(f, "I/O error: {e}"),
			Self::InvalidPhaseCountValue(val) => write!(f, "Invalid phase count value: {val}"),
			Self::InvalidSynergyUnitCount(count) => write!(f, "Invalid Synergy unit count for the model length: {count}"),
			#[cfg(feature = "discover")]
			Self::Mdns(e) => write!(f, "mDNS error: {e}"),
		}
	}
}

impl std::error::Error for Error {}

impl From<modbus::Error> for Error {
	fn from(e: modbus::Error) -> Self {
		Error::Modbus(e)
	}
}

impl From<std::io::Error> for Error {
	fn from(e: std::io::Error) -> Self {
		Error::Io(e)
	}
}

#[cfg(feature = "discover")]
impl From<mdns_sd::Error> for Error {
	fn from(e: mdns_sd::Error) -> Self {
		Error::Mdns(e)
	}
}
