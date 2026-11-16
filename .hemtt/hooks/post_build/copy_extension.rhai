if HEMTT.is_build() || HEMTT.is_release() {
    for bin_name in ["tbd_3den_tools_x64.dll", "tbd_mcp.exe"] {
        let source = HEMTT_RFS.join(bin_name);
        if !source.is_file() {
            fatal(bin_name + " is missing from the project root. Run ./build.sh (Linux) or build.bat (Windows) to build and stage Windows binaries before running HEMTT.");
        }

        let destination = HEMTT_OUT.join(bin_name);
        if !source.copy(destination) {
            fatal("Failed to copy " + bin_name + " to the mod root.");
        }
        if !destination.is_file() {
            fatal(bin_name + " is missing from the built mod root.");
        }
        print("Windows binary " + bin_name + " staged at the mod root.");
    }
}
