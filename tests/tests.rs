use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use solaredge_modbus::{EnergyCounter, Error, TcpClient};
#[cfg(feature = "discover")]
use solaredge_modbus::{Slot, SlotNumber, discover_with_mdns};
#[cfg(feature = "discover")]
use tokio::sync::{Mutex, MutexGuard};

fn mock_client(responses: Vec<(u16, Vec<u16>)>) -> (TcpClient, thread::JoinHandle<()>) {
	let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
	let port = listener.local_addr().unwrap().port();
	let server = thread::spawn(move || {
		let (mut stream, _) = listener.accept().unwrap();
		stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
		stream.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
		for (address, values) in responses {
			let mut request = [0u8; 12];
			stream.read_exact(&mut request).unwrap();
			assert_eq!(request[7], 3); // Read holding registers.
			assert_eq!(u16::from_be_bytes([request[8], request[9]]), address);
			assert_eq!(usize::from(u16::from_be_bytes([request[10], request[11]])), values.len());
			let byte_count = (values.len() * 2) as u8;
			let mut response = request[..4].to_vec();
			response.extend_from_slice(&(u16::from(byte_count) + 3).to_be_bytes());
			response.extend_from_slice(&[request[6], 3, byte_count]);
			for value in values {
				response.extend_from_slice(&value.to_be_bytes());
			}
			stream.write_all(&response).unwrap();
		}
	});
	(TcpClient::new("127.0.0.1", port, 1).unwrap(), server)
}

#[test]
fn getters_report_unavailable_values_and_scales() {
	let (mut client, server) = mock_client(vec![
		(40002, vec![0xffff]),         // Common model ID.
		(40069, vec![0xffff]),         // Inverter model ID.
		(40107, vec![0xffff]),         // Status.
		(40108, vec![0xffff]),         // Vendor status.
		(40119, vec![0xffff, 0xffff]), // 32-bit vendor status.
		(40074, vec![0xffff, 0]),      // Unsigned measurement with adjacent scale.
		(40083, vec![0x8000, 0]),      // Signed measurement with adjacent scale.
		(40083, vec![123, 0x8000]),    // Unavailable adjacent scale.
		(40071, vec![123]),            // Measurement and scale in separate requests.
		(40075, vec![0x8000]),
		(40103, vec![0x8000]), // Unavailable measurement with separate valid scale.
		(40106, vec![0]),
		(40083, vec![(-123i16) as u16, (-1i16) as u16]),
		(40093, vec![0, 0, 0]), // Zero and maximum are valid accumulator values.
		(40093, vec![0xffff, 0xffff, (-1i16) as u16]),
		(40093, vec![0, 1, 0x8000]), // Accumulator with unavailable scale.
		(40083, vec![123, i16::MAX as u16]),
		(40093, vec![0, 1, (-11i16) as u16]),
		(40093, vec![0, 1, 256]), // Would become zero if narrowed before validation.
	]);
	assert!(matches!(client.model_id(), Err(Error::NotImplemented)));
	assert!(matches!(client.phase_count(), Err(Error::NotImplemented)));
	assert!(matches!(client.status(), Err(Error::NotImplemented)));
	assert!(matches!(client.status_vendor(), Err(Error::NotImplemented)));
	assert!(matches!(client.status_vendor4(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_current_c(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_power(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_power(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_current(), Err(Error::NotImplemented)));
	assert!(matches!(client.temp_sink(), Err(Error::NotImplemented)));
	assert_eq!(client.ac_power().unwrap(), -12.3);
	assert_eq!(client.energy_wh().unwrap(), EnergyCounter { value: 0, scale: 0 });
	assert_eq!(
		client.energy_wh().unwrap(),
		EnergyCounter {
			value: u64::from(u32::MAX),
			scale: -1
		}
	);
	assert!(matches!(client.energy_wh(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_power(), Err(Error::InvalidScaleFactor(i16::MAX))));
	assert!(matches!(client.energy_wh(), Err(Error::InvalidScaleFactor(-11))));
	assert!(matches!(client.energy_wh(), Err(Error::InvalidScaleFactor(256))));
	server.join().unwrap();
}

// Serialize hardware tests because SolarEdge allows one session per inverter.
#[cfg(feature = "discover")]
async fn hw_lock() -> MutexGuard<'static, ()> {
	static LOCK: Mutex<()> = Mutex::const_new(());
	LOCK.lock().await
}

#[cfg(feature = "discover")]
#[tokio::test]
#[ignore] // requires a real inverter on the local network
async fn it_works() -> Result<(), Box<dyn std::error::Error>> {
	#![allow(unused_must_use)]
	let hosts = discover_with_mdns(Duration::from_secs(3), 1).await?;
	let host_info = hosts.into_iter().next().ok_or("No host found")?;
	let _guard = hw_lock().await;
	let mut client = TcpClient::new_from_host_info(&host_info)?;
	dbg!(client.spec_id());
	dbg!(client.model_id());
	dbg!(client.manufacturer());
	dbg!(client.model());
	dbg!(client.version());
	dbg!(client.serial_number());
	dbg!(client.device_address());
	dbg!(client.phase_count());
	dbg!(client.ac_current());
	dbg!(client.ac_current_a());
	dbg!(client.ac_current_b());
	dbg!(client.ac_current_c());
	dbg!(client.ac_voltage_ab());
	dbg!(client.ac_voltage_bc());
	dbg!(client.ac_voltage_ca());
	dbg!(client.ac_voltage_an());
	dbg!(client.ac_voltage_bn());
	dbg!(client.ac_voltage_cn());
	dbg!(client.ac_power());
	dbg!(client.ac_frequency());
	dbg!(client.ac_va());
	dbg!(client.ac_var());
	dbg!(client.power_factor());
	dbg!(client.energy_wh());
	dbg!(client.dc_current());
	dbg!(client.dc_voltage());
	dbg!(client.dc_power());
	dbg!(client.temp_sink());
	dbg!(client.status());
	dbg!(client.status_vendor());
	dbg!(client.status_vendor4());

	Ok(())
}

// Discover all inverters and probe every slot, printing what each contains.
#[cfg(feature = "discover")]
#[tokio::test]
#[ignore] // requires inverters on the local network
async fn enumerate_slots() -> Result<(), Box<dyn std::error::Error>> {
	let hosts = discover_with_mdns(Duration::from_secs(5), 0).await?;
	if hosts.is_empty() {
		return Err("no inverters discovered".into());
	}
	let _guard = hw_lock().await;
	for host in &hosts {
		let mut inverter = TcpClient::new_from_host_info(host)?;
		println!("=== {} ===", host.hostname);
		for slot in SlotNumber::ALL {
			match inverter.open_slot(slot) {
				Ok(Slot::Meter(_)) => println!("  {slot:?}: Meter"),
				Ok(Slot::DerAc(_)) => println!("  {slot:?}: DerAc"),
				Ok(Slot::Empty) => println!("  {slot:?}: Empty"),
				Err(e) => println!("  {slot:?}: error ({e})"),
			}
		}
	}
	Ok(())
}

// Find the first Meter slot on any discovered inverter and exercise every method.
#[cfg(feature = "discover")]
#[tokio::test]
#[ignore] // requires an inverter with a meter slot on the local network
async fn meter_slot_all_reads() -> Result<(), Box<dyn std::error::Error>> {
	#![allow(unused_must_use)]
	let hosts = discover_with_mdns(Duration::from_secs(5), 0).await?;
	let _guard = hw_lock().await;
	for host in &hosts {
		let mut inverter = TcpClient::new_from_host_info(host)?;
		for slot in SlotNumber::ALL {
			let Ok(Slot::Meter(mut client)) = inverter.open_slot(slot) else {
				continue;
			};

			dbg!(client.manufacturer());
			dbg!(client.model());
			dbg!(client.option());
			dbg!(client.version());
			dbg!(client.serial_number());
			dbg!(client.device_address());
			dbg!(client.events());

			dbg!(client.ac_current());
			dbg!(client.ac_current_a());
			dbg!(client.ac_current_b());
			dbg!(client.ac_current_c());

			dbg!(client.ac_voltage_ln());
			dbg!(client.ac_voltage_an());
			dbg!(client.ac_voltage_bn());
			dbg!(client.ac_voltage_cn());
			dbg!(client.ac_voltage_ll());
			dbg!(client.ac_voltage_ab());
			dbg!(client.ac_voltage_bc());
			dbg!(client.ac_voltage_ca());
			dbg!(client.ac_frequency());

			dbg!(client.ac_power());
			dbg!(client.ac_power_a());
			dbg!(client.ac_power_b());
			dbg!(client.ac_power_c());

			dbg!(client.ac_va());
			dbg!(client.ac_va_a());
			dbg!(client.ac_va_b());
			dbg!(client.ac_va_c());

			dbg!(client.ac_var());
			dbg!(client.ac_var_a());
			dbg!(client.ac_var_b());
			dbg!(client.ac_var_c());

			dbg!(client.power_factor());
			dbg!(client.power_factor_a());
			dbg!(client.power_factor_b());
			dbg!(client.power_factor_c());

			dbg!(client.exported_wh());
			dbg!(client.exported_wh_a());
			dbg!(client.exported_wh_b());
			dbg!(client.exported_wh_c());
			dbg!(client.imported_wh());
			dbg!(client.imported_wh_a());
			dbg!(client.imported_wh_b());
			dbg!(client.imported_wh_c());

			dbg!(client.exported_vah());
			dbg!(client.exported_vah_a());
			dbg!(client.exported_vah_b());
			dbg!(client.exported_vah_c());
			dbg!(client.imported_vah());
			dbg!(client.imported_vah_a());
			dbg!(client.imported_vah_b());
			dbg!(client.imported_vah_c());

			dbg!(client.imported_varh_q1());
			dbg!(client.imported_varh_q1_a());
			dbg!(client.imported_varh_q1_b());
			dbg!(client.imported_varh_q1_c());
			dbg!(client.imported_varh_q2());
			dbg!(client.imported_varh_q2_a());
			dbg!(client.imported_varh_q2_b());
			dbg!(client.imported_varh_q2_c());
			dbg!(client.exported_varh_q3());
			dbg!(client.exported_varh_q3_a());
			dbg!(client.exported_varh_q3_b());
			dbg!(client.exported_varh_q3_c());
			dbg!(client.exported_varh_q4());
			dbg!(client.exported_varh_q4_a());
			dbg!(client.exported_varh_q4_b());
			dbg!(client.exported_varh_q4_c());

			dbg!(client.grid_power_and_voltage());

			return Ok(());
		}
	}
	Err("no Meter slot found on any discovered inverter".into())
}

// Find the first DerAc slot on any discovered inverter and exercise every method.
#[cfg(feature = "discover")]
#[tokio::test]
#[ignore] // requires an inverter with a DER AC slot on the local network
async fn der_ac_slot_all_reads() -> Result<(), Box<dyn std::error::Error>> {
	#![allow(unused_must_use)]
	let hosts = discover_with_mdns(Duration::from_secs(5), 0).await?;
	let _guard = hw_lock().await;
	for host in &hosts {
		let mut inverter = TcpClient::new_from_host_info(host)?;
		for slot in SlotNumber::ALL {
			let Ok(Slot::DerAc(mut client)) = inverter.open_slot(slot) else {
				continue;
			};

			dbg!(client.state());
			dbg!(client.inverter_state());
			dbg!(client.connection_status());
			dbg!(client.alarms());
			dbg!(client.der_mode());
			dbg!(client.alarm_info());

			dbg!(client.ac_power());
			dbg!(client.ac_va());
			dbg!(client.ac_var());
			dbg!(client.ac_power_factor());
			dbg!(client.ac_current());
			dbg!(client.ac_voltage_ll());
			dbg!(client.ac_voltage_ln());
			dbg!(client.ac_frequency());

			dbg!(client.total_wh_injected());
			dbg!(client.total_wh_absorbed());
			dbg!(client.total_varh_injected());
			dbg!(client.total_varh_absorbed());

			dbg!(client.temp_ambient());
			dbg!(client.temp_cabinet());
			dbg!(client.temp_heatsink());
			dbg!(client.temp_transformer());
			dbg!(client.temp_switch());
			dbg!(client.temp_other());

			dbg!(client.ac_power_l1());
			dbg!(client.ac_va_l1());
			dbg!(client.ac_var_l1());
			dbg!(client.ac_power_factor_l1());
			dbg!(client.ac_current_l1());
			dbg!(client.ac_voltage_l1_l2());
			dbg!(client.ac_voltage_l1());
			dbg!(client.total_wh_injected_l1());
			dbg!(client.total_wh_absorbed_l1());

			dbg!(client.ac_power_l2());
			dbg!(client.ac_va_l2());
			dbg!(client.ac_var_l2());
			dbg!(client.ac_power_factor_l2());
			dbg!(client.ac_current_l2());
			dbg!(client.ac_voltage_l2_l3());
			dbg!(client.ac_voltage_l2());
			dbg!(client.total_wh_injected_l2());
			dbg!(client.total_wh_absorbed_l2());

			dbg!(client.ac_power_l3());
			dbg!(client.ac_va_l3());
			dbg!(client.ac_var_l3());
			dbg!(client.ac_power_factor_l3());
			dbg!(client.ac_current_l3());
			dbg!(client.ac_voltage_l3_l1());
			dbg!(client.ac_voltage_l3());
			dbg!(client.total_wh_injected_l3());
			dbg!(client.total_wh_absorbed_l3());

			dbg!(client.throttle_pct());
			dbg!(client.throttle_source());

			return Ok(());
		}
	}
	Err("no DerAc slot found on any discovered inverter".into())
}
