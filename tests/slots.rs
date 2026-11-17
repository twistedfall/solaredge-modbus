use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use solaredge_modbus::tcp_client::PhaseCount;
use solaredge_modbus::{DerAcClient, EnergyCounter, Error, MeterClient, Slot, SlotNumber, TcpClient};

/// Each script is served on exactly one TCP connection. Addresses and register counts
/// are checked against the documented wire layout, rather than the client's enums.
fn mock_server(responses: Vec<(u16, Vec<u16>)>) -> (u16, JoinHandle<()>) {
	let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
	let port = listener.local_addr().unwrap().port();
	let server = thread::spawn(move || {
		let (mut stream, _) = listener.accept().unwrap();
		stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
		stream.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
		for (address, values) in responses {
			let mut request = [0u8; 12];
			stream.read_exact(&mut request).unwrap();
			assert_eq!(request[6], 1); // Modbus unit ID.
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
	(port, server)
}

#[test]
fn der_ac_type_decodes_the_wiring_enum() {
	let replies = [0, 1, 2, 3, 0xffff].map(|value| (40123, vec![value]));
	let (mut client, server) = der_client(replies.to_vec());
	assert_eq!(client.ac_type().unwrap(), PhaseCount::SinglePhase);
	assert_eq!(client.ac_type().unwrap(), PhaseCount::SplitPhase);
	assert_eq!(client.ac_type().unwrap(), PhaseCount::ThreePhase);
	assert!(matches!(client.ac_type(), Err(Error::InvalidPhaseCountValue(3))));
	assert!(matches!(client.ac_type(), Err(Error::NotImplemented)));
	server.join().unwrap();
}

fn open_der(port: u16, slot: SlotNumber) -> DerAcClient<'static> {
	let Slot::DerAc(client) = Slot::open("127.0.0.1", port, 1, slot).unwrap() else {
		panic!("expected DER");
	};
	client
}

fn open_meter(port: u16, slot: SlotNumber) -> MeterClient<'static> {
	let Slot::Meter(client) = Slot::open("127.0.0.1", port, 1, slot).unwrap() else {
		panic!("expected meter");
	};
	client
}

fn der_client(responses: Vec<(u16, Vec<u16>)>) -> (DerAcClient<'static>, JoinHandle<()>) {
	let mut script = vec![(40121, vec![701, 153])];
	script.extend(responses);
	let (port, server) = mock_server(script);
	(open_der(port, SlotNumber::One), server)
}

fn meter_client(responses: Vec<(u16, Vec<u16>)>) -> (MeterClient<'static>, JoinHandle<()>) {
	let mut script = vec![(40121, vec![1, 65]), (40188, vec![203, 105]), (40123, vec![0x5345])];
	script.extend(responses);
	let (port, server) = mock_server(script);
	(open_meter(port, SlotNumber::One), server)
}

#[test]
fn der_phase_voltages_use_line_to_line_then_line_to_neutral_registers() {
	let (mut client, server) = der_client(vec![
		(40167, vec![4000]),
		(40235, vec![0xffff]),
		(40168, vec![2300]),
		(40235, vec![0xffff]),
		(40190, vec![4100]),
		(40235, vec![0xffff]),
		(40191, vec![2400]),
		(40235, vec![0xffff]),
		(40213, vec![4200]),
		(40235, vec![0xffff]),
		(40214, vec![2500]),
		(40235, vec![0xffff]),
	]);
	assert_eq!(client.ac_voltage_l1_l2().unwrap(), 400.0);
	assert_eq!(client.ac_voltage_l1().unwrap(), 230.0);
	assert_eq!(client.ac_voltage_l2_l3().unwrap(), 410.0);
	assert_eq!(client.ac_voltage_l2().unwrap(), 240.0);
	assert_eq!(client.ac_voltage_l3_l1().unwrap(), 420.0);
	assert_eq!(client.ac_voltage_l3().unwrap(), 250.0);
	server.join().unwrap();
}

#[test]
fn der_phase_power_factor_and_current_are_signed() {
	let (mut client, server) = der_client(vec![
		(40165, vec![(-100i16) as u16]),
		(40238, vec![(-2i16) as u16]),
		(40166, vec![(-10i16) as u16]),
		(40234, vec![0xffff]),
		(40188, vec![(-100i16) as u16]),
		(40238, vec![(-2i16) as u16]),
		(40189, vec![(-10i16) as u16]),
		(40234, vec![0xffff]),
		(40211, vec![(-100i16) as u16]),
		(40238, vec![(-2i16) as u16]),
		(40212, vec![(-10i16) as u16]),
		(40234, vec![0xffff]),
		(40165, vec![0x8000]),
		(40238, vec![0]),
		(40166, vec![0x8000]),
		(40234, vec![0]),
		(40165, vec![0xffff]),
		(40238, vec![0]),
	]);
	assert_eq!(client.ac_power_factor_l1().unwrap(), -1.0);
	assert_eq!(client.ac_current_l1().unwrap(), -1.0);
	assert_eq!(client.ac_power_factor_l2().unwrap(), -1.0);
	assert_eq!(client.ac_current_l2().unwrap(), -1.0);
	assert_eq!(client.ac_power_factor_l3().unwrap(), -1.0);
	assert_eq!(client.ac_current_l3().unwrap(), -1.0);
	assert!(matches!(client.ac_power_factor_l1(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_current_l1(), Err(Error::NotImplemented)));
	assert_eq!(client.ac_power_factor_l1().unwrap(), -1.0);
	server.join().unwrap();
}

#[test]
fn der_measurement_and_scale_sentinels_return_not_implemented_for_every_numeric_type() {
	let (mut client, server) = der_client(vec![
		(40131, vec![0x8000]),
		(40237, vec![0]),
		(40131, vec![123]),
		(40237, vec![0x8000]),
		(40136, vec![0xffff]),
		(40235, vec![0]),
		(40136, vec![230]),
		(40235, vec![0x8000]),
		(40138, vec![0xffff, 0xffff]),
		(40236, vec![0]),
		(40138, vec![0, 50]),
		(40236, vec![0x8000]),
		(40140, vec![0xffff; 4]),
		(40241, vec![0]),
		(40140, vec![0, 0, 0, 123]),
		(40241, vec![0x8000]),
		(40140, vec![0, 1, 2, 3]),
		(40241, vec![0]),
		(40125, vec![0xffff]),
		(40129, vec![0xffff, 0xffff]),
		(40231, vec![0xffff]),
		(40232, vec![0xffff, 0xffff]),
	]);
	assert!(matches!(client.ac_power(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_power(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_voltage_ll(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_voltage_ll(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_frequency(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_frequency(), Err(Error::NotImplemented)));
	assert!(matches!(client.total_wh_injected(), Err(Error::NotImplemented)));
	assert!(matches!(client.total_wh_injected(), Err(Error::NotImplemented)));
	assert_eq!(
		client.total_wh_injected().unwrap(),
		EnergyCounter {
			value: 4295098371,
			scale: 0
		}
	);
	assert!(matches!(client.inverter_state(), Err(Error::NotImplemented)));
	assert!(matches!(client.der_mode(), Err(Error::NotImplemented)));
	assert!(matches!(client.throttle_pct(), Err(Error::NotImplemented)));
	assert!(matches!(client.throttle_source(), Err(Error::NotImplemented)));
	server.join().unwrap();
}

#[test]
fn der_energy_counters_preserve_large_values_and_signed_scales() {
	let (mut client, server) = der_client(vec![
		(40140, vec![0x0020, 0, 0, 1]), // 2^53 + 1 cannot be represented exactly by f64.
		(40241, vec![(-2i16) as u16]),
		(40196, vec![0xffff, 0xffff, 0xffff, 0xfffe]), // Largest implemented uint64.
		(40241, vec![2]),
		(40177, vec![0, 0, 0, 0]),
		(40242, vec![0]),
		(40227, vec![0, 0, 0, 123]),
		(40242, vec![(-1i16) as u16]),
	]);
	assert_eq!(
		client.total_wh_injected().unwrap(),
		EnergyCounter {
			value: 9_007_199_254_740_993,
			scale: -2
		}
	);
	assert_eq!(
		client.total_wh_absorbed_l2().unwrap(),
		EnergyCounter {
			value: u64::MAX - 1,
			scale: 2
		}
	);
	assert_eq!(client.total_varh_injected_l1().unwrap(), EnergyCounter { value: 0, scale: 0 });
	let counter = client.total_varh_absorbed_l3().unwrap();
	assert_eq!(counter, EnergyCounter { value: 123, scale: -1 });
	assert_eq!(counter.as_f64(), 12.3);
	server.join().unwrap();
}

#[test]
fn meter_rejects_sentinels_but_preserves_accumulator_extremes() {
	let (mut client, server) = meter_client(vec![
		(40206, vec![0x8000]),
		(40210, vec![0]),
		(40206, vec![123]),
		(40210, vec![0x8000]),
		(40204, vec![0x8000, 0]), // Frequency and adjacent scale.
		(40204, vec![50, 0x8000]),
		(40206, vec![(-123i16) as u16]),
		(40210, vec![0xffff]),
		(40226, vec![0, 0]),
		(40242, vec![0]),
		(40226, vec![0xffff, 0xffff]),
		(40242, vec![2]),
		(40226, vec![0, 1]),
		(40242, vec![0x8000]),
	]);
	assert_eq!(client.model_id(), 203);
	assert!(matches!(client.ac_power(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_power(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_frequency(), Err(Error::NotImplemented)));
	assert!(matches!(client.ac_frequency(), Err(Error::NotImplemented)));
	assert_eq!(client.ac_power().unwrap(), -12.3);
	assert_eq!(client.exported_wh().unwrap(), EnergyCounter { value: 0, scale: 0 });
	assert_eq!(
		client.exported_wh().unwrap(),
		EnergyCounter {
			value: u64::from(u32::MAX),
			scale: 2
		}
	);
	assert!(matches!(client.exported_wh(), Err(Error::NotImplemented)));
	server.join().unwrap();
}

#[test]
fn combined_grid_read_checks_measurements_and_scales() {
	let (mut client, server) = meter_client(vec![
		(40200, vec![2300, 0, 0, 0xffff, 0, 0, (-123i16) as u16, 0, 0, 0, 0xffff]),
		(40200, vec![0x8000, 0, 0, 0, 0, 0, 123, 0, 0, 0, 0]),
		(40200, vec![230, 0, 0, 0, 0, 0, 123, 0, 0, 0, 0x8000]),
	]);
	assert_eq!(client.grid_power_and_voltage().unwrap(), (-12.3, 230.0));
	assert!(matches!(client.grid_power_and_voltage(), Err(Error::NotImplemented)));
	assert!(matches!(client.grid_power_and_voltage(), Err(Error::NotImplemented)));
	server.join().unwrap();
}

#[test]
fn combined_grid_read_uses_line_to_neutral_voltage_when_line_to_line_is_unavailable() {
	let (mut client, server) = meter_client(vec![(
		40195,
		vec![2300, 0, 0, 0, 0x8000, 0x8000, 0x8000, 0x8000, 0xffff, 0, 0, 123, 0, 0, 0, 2],
	)]);
	assert_eq!(client.grid_power_and_voltage_ln().unwrap(), (12300.0, 230.0));
	server.join().unwrap();
}

#[test]
fn events_do_not_overlap_the_next_slot() {
	for (slot, base) in [(SlotNumber::One, 40121), (SlotNumber::Two, 40295), (SlotNumber::Three, 40469)] {
		let mut script = vec![(40121, vec![1, 65])];
		if base != 40121 {
			script.push((base, vec![1, 65]));
		}
		script.extend([
			(base + 67, vec![203, 105]),
			(base + 2, vec![0x5345]),
			(base + 172, vec![0x1234, 0x5678]),
		]);
		let (port, server) = mock_server(script);
		let mut client = open_meter(port, slot);
		assert_eq!(client.events().unwrap(), 0x12345678);
		server.join().unwrap();
	}
}

#[test]
fn synergy_extension_shifts_every_meter_position() {
	for (length, shift) in [(48, 50), (68, 70)] {
		for (slot, base) in [(SlotNumber::One, 40121), (SlotNumber::Two, 40295), (SlotNumber::Three, 40469)] {
			let base = base + shift;
			let (port, server) = mock_server(vec![
				(40121, vec![160, length]),
				(base, vec![1, 65]),
				(base + 67, vec![202, 105]),
				(base + 2, vec![0x5345]),
				(base + 85, vec![123]),
				(base + 89, vec![0xffff]),
			]);
			let mut client = open_meter(port, slot);
			assert_eq!(client.model_id(), 202);
			assert_eq!(client.ac_power().unwrap(), 12.3);
			server.join().unwrap();
		}
	}
}

#[test]
fn synergy_exposes_unit_data_and_releases_the_inverter_session() {
	for (length, count, unit_base) in [(48, 2, 40151), (68, 3, 40171)] {
		let (port, server) = mock_server(vec![
			(40121, vec![160, length]),
			(40129, vec![count]),
			(unit_base, vec![count - 1]),
			(unit_base + 1, vec![0x55c3, 0xa900, 0, 0, 0, 0, 0, 0]),
			(unit_base + 9, vec![321]),
			(40123, vec![0xffff]),
			(unit_base + 10, vec![840]),
			(40124, vec![0]),
			(unit_base + 11, vec![27]),
			(40125, vec![2]),
			(unit_base + 16, vec![(-10i16) as u16]),
			(40083, vec![123, 0]),
		]);
		let mut inverter = TcpClient::new("127.0.0.1", port, 1).unwrap();
		{
			let mut synergy = inverter.open_synergy().unwrap().unwrap();
			assert_eq!(synergy.model_id(), 160);
			assert_eq!(synergy.model_length(), length);
			assert_eq!(synergy.unit_count(), count);
			assert!(synergy.unit(count).is_none());
			let mut unit = synergy.unit(count - 1).unwrap();
			assert_eq!(unit.id().unwrap(), count - 1);
			assert_eq!(unit.id_string().unwrap(), "Ué");
			assert_eq!(unit.dc_current().unwrap(), 32.1);
			assert_eq!(unit.dc_voltage().unwrap(), 840.0);
			assert_eq!(unit.dc_power().unwrap(), 2700.0);
			assert_eq!(unit.temperature().unwrap(), -10);
		}
		assert_eq!(inverter.ac_power().unwrap(), 123.0);
		server.join().unwrap();
	}
}

#[test]
fn synergy_checks_for_the_extension_and_validates_the_unit_count() {
	let (port, server) = mock_server(vec![(40121, vec![1, 65]), (40121, vec![160, 48]), (40129, vec![3])]);
	let mut inverter = TcpClient::new("127.0.0.1", port, 1).unwrap();
	assert!(inverter.open_synergy().unwrap().is_none());
	assert!(matches!(inverter.open_synergy(), Err(Error::InvalidSynergyUnitCount(3))));
	server.join().unwrap();
}

#[test]
fn one_connection_can_poll_the_inverter_empty_slots_meters_and_der_repeatedly() {
	let mut script = Vec::new();
	for _ in 0..2 {
		script.extend([
			(40083, vec![111, 0]),
			(40121, vec![0xffff, 0xffff]), // Empty slot preserves the session.
			(40121, vec![0xffff, 0xffff]),
			(40295, vec![1, 65]),
			(40362, vec![203, 105]),
			(40297, vec![0x5345]),
			(40380, vec![222]),
			(40384, vec![0]),
			(40121, vec![0xffff, 0xffff]),
			(40469, vec![701, 153]),
			(40479, vec![333]),
			(40585, vec![0]),
		]);
	}
	script.push((40083, vec![444, 0]));
	let (port, server) = mock_server(script);
	let mut inverter = TcpClient::new("127.0.0.1", port, 1).unwrap();
	for _ in 0..2 {
		assert_eq!(inverter.ac_power().unwrap(), 111.0);
		assert!(matches!(inverter.open_slot(SlotNumber::One).unwrap(), Slot::Empty));
		{
			let Slot::Meter(mut meter) = inverter.open_slot(SlotNumber::Two).unwrap() else {
				panic!("expected meter");
			};
			assert_eq!(meter.ac_power().unwrap(), 222.0);
		}
		{
			let Slot::DerAc(mut der) = inverter.open_slot(SlotNumber::Three).unwrap() else {
				panic!("expected DER");
			};
			assert_eq!(der.ac_power().unwrap(), 333.0);
		}
	}
	assert_eq!(inverter.ac_power().unwrap(), 444.0);
	server.join().unwrap();
}

#[test]
fn inverter_session_survives_unsupported_models_and_invalid_lengths() {
	let (port, server) = mock_server(vec![
		(40121, vec![999, 153]),
		(40121, vec![701, 1]),
		(40121, vec![160, 0xffff]),
		(40083, vec![123, 0]),
	]);
	let mut inverter = TcpClient::new("127.0.0.1", port, 1).unwrap();
	assert!(matches!(
		inverter.open_slot(SlotNumber::One),
		Err(Error::UnsupportedSlotModel(999))
	));
	assert!(matches!(
		inverter.open_slot(SlotNumber::One),
		Err(Error::InvalidModelLength {
			model_id: 701,
			length: 1
		})
	));
	assert!(matches!(
		inverter.open_slot(SlotNumber::One),
		Err(Error::InvalidModelLength {
			model_id: 160,
			length: 0xffff
		})
	));
	assert_eq!(inverter.ac_power().unwrap(), 123.0);
	server.join().unwrap();
}

#[test]
fn slot_probe_propagates_connection_failure() {
	// Closing before the first response must produce an error, never Slot::Empty.
	let (port, server) = mock_server(vec![]);
	let mut inverter = TcpClient::new("127.0.0.1", port, 1).unwrap();
	assert!(inverter.open_slot(SlotNumber::One).is_err());
	server.join().unwrap();
}

#[test]
fn hostname_connection_can_reach_an_ipv4_only_server() {
	let (port, server) = mock_server(vec![(40083, vec![123, 0])]);
	let mut inverter = TcpClient::new("localhost", port, 1).unwrap();
	assert_eq!(inverter.ac_power().unwrap(), 123.0);
	server.join().unwrap();
}

#[test]
fn slot_open_returns_empty_or_the_detected_client() {
	let (port, server) = mock_server(vec![(40121, vec![0xffff, 0xffff])]);
	assert!(matches!(
		Slot::open("127.0.0.1", port, 1, SlotNumber::One).unwrap(),
		Slot::Empty
	));
	server.join().unwrap();
	let (port, server) = mock_server(vec![(40121, vec![701, 153])]);
	assert!(matches!(
		Slot::open("127.0.0.1", port, 1, SlotNumber::One).unwrap(),
		Slot::DerAc(_)
	));
	server.join().unwrap();
	let (port, server) = mock_server(vec![(40121, vec![1, 65]), (40188, vec![204, 105]), (40123, vec![0x5345])]);
	let Slot::Meter(client) = Slot::open("127.0.0.1", port, 1, SlotNumber::One).unwrap() else {
		panic!("expected meter");
	};
	assert_eq!(client.model_id(), 204);
	server.join().unwrap();
}
