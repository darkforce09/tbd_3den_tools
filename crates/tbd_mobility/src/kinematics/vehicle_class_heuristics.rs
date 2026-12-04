//! Pure offline heuristic fallback mapping `CfgVehicles` class names to [`VehiclePhysicsSpec`].

use tbd_protocol::messages::mobility::VehiclePhysicsSpec;

/// Infers a realistic [`VehiclePhysicsSpec`] from a class name when live 3DEN `CfgVehicles` is unavailable.
pub fn fallback_spec_from_classname(class_name: &str) -> VehiclePhysicsSpec {
    let clean = if class_name.trim().is_empty() {
        "B_MRAP_01_F"
    } else {
        class_name.trim()
    };
    let low = clean.to_ascii_lowercase();
    if low.contains("soldier")
        || low.contains("rifleman")
        || low.contains("infantry")
        || low == "foot"
    {
        return VehiclePhysicsSpec {
            class_name: clean.to_string(),
            display_name: clean.to_string(),
            simulation: "soldier".to_string(),
            max_speed_kmh: 18.0,
            engine_power_kw: 0.5,
            peak_torque_nm: 0.0,
            mass_kg: 95.0,
            terrain_coef: 1.0,
            hull_width_m: 0.6,
            hull_length_m: 0.6,
            hull_height_m: 1.8,
            rotor_radius_m: 0.0,
            amphibious: true,
            crew_seats: 1,
            cargo_seats: 0,
        };
    }
    if low.contains("heli") || low.contains("nh90") || low.contains("mi8") || low.contains("uh60") {
        return VehiclePhysicsSpec {
            class_name: clean.to_string(),
            display_name: clean.to_string(),
            simulation: "helicopterrtd".to_string(),
            max_speed_kmh: 270.0,
            engine_power_kw: 2400.0,
            peak_torque_nm: 0.0,
            mass_kg: 8500.0,
            terrain_coef: 0.0,
            hull_width_m: 4.2,
            hull_length_m: 16.5,
            hull_height_m: 4.5,
            rotor_radius_m: 8.2,
            amphibious: false,
            crew_seats: 2,
            cargo_seats: 14,
        };
    }
    if low.contains("tank") || low.contains("bmp") || low.contains("m2a") || low.contains("t72") {
        return VehiclePhysicsSpec {
            class_name: clean.to_string(),
            display_name: clean.to_string(),
            simulation: "tankx".to_string(),
            max_speed_kmh: 65.0,
            engine_power_kw: 450.0,
            peak_torque_nm: 2200.0,
            mass_kg: 18_500.0,
            terrain_coef: 0.0,
            hull_width_m: 3.2,
            hull_length_m: 6.8,
            hull_height_m: 2.6,
            rotor_radius_m: 0.0,
            amphibious: low.contains("bmp"),
            crew_seats: 3,
            cargo_seats: 8,
        };
    }
    if low.contains("quad") || low.contains("bike") || low.contains("m1030") || low.contains("yava")
    {
        return VehiclePhysicsSpec {
            class_name: clean.to_string(),
            display_name: clean.to_string(),
            simulation: "carx".to_string(),
            max_speed_kmh: 110.0,
            engine_power_kw: 85.0,
            peak_torque_nm: 140.0,
            mass_kg: 450.0,
            terrain_coef: 1.4,
            hull_width_m: 1.1,
            hull_length_m: 2.2,
            hull_height_m: 1.3,
            rotor_radius_m: 0.0,
            amphibious: false,
            crew_seats: 1,
            cargo_seats: 1,
        };
    }
    if low.contains("truck")
        || low.contains("ural")
        || low.contains("t810")
        || low.contains("hemtt")
    {
        return VehiclePhysicsSpec {
            class_name: clean.to_string(),
            display_name: clean.to_string(),
            simulation: "carx".to_string(),
            max_speed_kmh: 92.0,
            engine_power_kw: 260.0,
            peak_torque_nm: 1350.0,
            mass_kg: 10_800.0,
            terrain_coef: 1.8,
            hull_width_m: 2.6,
            hull_length_m: 7.8,
            hull_height_m: 3.1,
            rotor_radius_m: 0.0,
            amphibious: false,
            crew_seats: 2,
            cargo_seats: 14,
        };
    }
    if low.contains("btr")
        || low.contains("apc")
        || low.contains("marshall")
        || low.contains("stryker")
    {
        return VehiclePhysicsSpec {
            class_name: clean.to_string(),
            display_name: clean.to_string(),
            simulation: "carx".to_string(),
            max_speed_kmh: 90.0,
            engine_power_kw: 240.0,
            peak_torque_nm: 1100.0,
            mass_kg: 15_200.0,
            terrain_coef: 1.2,
            hull_width_m: 2.9,
            hull_length_m: 7.6,
            hull_height_m: 2.5,
            rotor_radius_m: 0.0,
            amphibious: true,
            crew_seats: 3,
            cargo_seats: 9,
        };
    }

    VehiclePhysicsSpec {
        class_name: clean.to_string(),
        display_name: clean.to_string(),
        simulation: "carx".to_string(),
        max_speed_kmh: 135.0,
        engine_power_kw: 185.0,
        peak_torque_nm: 580.0,
        mass_kg: 3400.0,
        terrain_coef: 1.45,
        hull_width_m: 2.3,
        hull_length_m: 5.1,
        hull_height_m: 2.2,
        rotor_radius_m: 0.0,
        amphibious: false,
        crew_seats: 2,
        cargo_seats: 4,
    }
}
