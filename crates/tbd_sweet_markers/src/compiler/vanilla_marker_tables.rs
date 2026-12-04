//! Default vanilla Arma 3 `CfgMarkerColors` and `CfgMarkers` lookup tables.

/// Ordered `CfgMarkerColors` and `CfgMarkers` class-name tables used to resolve
/// numeric indices inside `swt_markers_a3` clipboard arrays.
#[derive(Debug, Clone)]
pub struct SweetMarkerTables {
    /// Ordered `CfgMarkerColors` names matching modset index order.
    pub colors: Vec<String>,
    /// Ordered `CfgMarkers` names matching modset index order.
    pub markers: Vec<String>,
}

/// Returns the default vanilla Arma 3 color and marker tables when no live 3DEN
/// modset table or request override is supplied.
pub fn default_vanilla_marker_tables() -> SweetMarkerTables {
    let colors = [
        "Default",
        "ColorBlack",
        "ColorGrey",
        "ColorRed",
        "ColorBrown",
        "ColorOrange",
        "ColorYellow",
        "ColorKhaki",
        "ColorGreen",
        "ColorBlue",
        "ColorPink",
        "ColorWhite",
        "ColorWEST",
        "ColorEAST",
        "ColorGUER",
        "ColorCIV",
        "ColorUNKNOWN",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    let markers = [
        "hd_dot",
        "hd_objective",
        "hd_flag",
        "hd_arrow",
        "hd_ambush",
        "hd_destroy",
        "hd_start",
        "hd_end",
        "hd_pickup",
        "hd_join",
        "hd_warning",
        "hd_unknown",
        "mil_dot",
        "mil_objective",
        "mil_flag",
        "mil_arrow",
        "mil_arrow2",
        "mil_ambush",
        "mil_destroy",
        "mil_start",
        "mil_end",
        "mil_pickup",
        "mil_join",
        "mil_warning",
        "mil_triangle",
        "mil_box",
        "mil_circle",
        "b_hq",
        "b_inf",
        "b_motor_inf",
        "b_mech_inf",
        "b_armor",
        "b_recon",
        "b_air",
        "b_plane",
        "b_uav",
        "o_hq",
        "o_inf",
        "o_motor_inf",
        "o_mech_inf",
        "o_armor",
        "o_recon",
        "o_air",
        "o_plane",
        "o_uav",
        "n_hq",
        "n_inf",
        "n_motor_inf",
        "n_mech_inf",
        "n_armor",
        "n_recon",
        "n_air",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    SweetMarkerTables { colors, markers }
}
