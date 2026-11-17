//! # SolarEdge modbus client for Rust
//!
//! Enables access to the SolarEdge equipment over the local network via the
//! [Modbus protocol](https://knowledge-center.solaredge.com/sites/kc/files/sunspec-implementation-technical-note.pdf)
//! (solar panels, inverters, meters) with the nice typed Rust interface.
//!
//! At the moment only the TCP transport is supported, as this is the only way I can test it, but I'm open for contributions to
//! add support for serial or other transports.
//!
//! Modbus TCP might need to be enabled first, see for example
//! [this guide](https://github.com/binsentsu/home-assistant-solaredge-modbus#enabling-modbus-tcp-on-solaredge-inverter).
//!
//! An optional `discover` feature is available to find the inverters on the local network using mDNS.
//! Enable it to use the following example:
//!
//! ```sh
//! cargo add solaredge-modbus --features discover
//! ```
//!
//! ```
//! # #[cfg(feature = "discover")]
//! # {
//! use solaredge_modbus::{TcpClient, discover_with_mdns};
//! use std::time::Duration;
//!
//! async fn run() -> Result<(), Box<dyn std::error::Error>> {
//!    let hosts = discover_with_mdns(Duration::from_secs(3), 1).await?;
//!    let host_info = hosts.into_iter().next().ok_or("No host found")?;
//!    let mut client = TcpClient::new_from_host_info(&host_info)?;
//!    let lifetime_energy = client.energy_wh()?;
//!    Ok(())
//! }
//! # }
//! ```
//!
//! Meter slots can borrow the inverter's connection, allowing all measurements to use
//! one Modbus TCP session:
//!
//! ```no_run
//! use solaredge_modbus::{Slot, SlotNumber, TcpClient};
//!
//! # fn main() -> Result<(), solaredge_modbus::Error> {
//! let mut inverter = TcpClient::new("192.168.1.100", 502, 1)?;
//! for slot in SlotNumber::ALL {
//!     match inverter.open_slot(slot)? {
//!         Slot::Meter(mut meter) => println!("Meter power: {} W", meter.ac_power()?),
//!         Slot::DerAc(mut der) => println!("DER power: {:?} W", der.ac_power()?),
//!         Slot::Empty => {}
//!     }
//! }
//! println!("Inverter power: {} W", inverter.ac_power()?);
//! # Ok(())
//! # }
//! ```
//!
//! Slot numbers follow register order and account for two- and three-unit Synergy
//! inverters. Use `TcpClient::open_synergy` to read individual units. Model 701 is
//! discovered when its header is at a probed slot address. Meter and DER getters
//! return `Error::NotImplemented` for unavailable values or scale factors.

pub use der_ac::DerAcClient;
pub use error::Error;
pub use meter::MeterClient;
pub use register::EnergyCounter;
pub use slot::{Slot, SlotNumber};
pub use synergy::{SynergyClient, SynergyUnit};
pub use tcp_client::TcpClient;

pub mod der_ac;
mod error;
pub mod meter;
mod register;
pub mod slot;
pub mod synergy;
pub mod tcp_client;
mod transport;
#[cfg(feature = "discover")]
pub use discover::{SolaredgeHostInfo, discover_with_mdns};
#[cfg(feature = "discover")]
pub mod discover;
