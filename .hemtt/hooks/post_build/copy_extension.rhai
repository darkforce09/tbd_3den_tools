if HEMTT.is_build() || HEMTT.is_release() {
    let dll_name = "tbd_3den_tools_x64.dll";
    let source = HEMTT_RFS.join(dll_name);
    if !source.is_file() {
        fatal(dll_name + " is missing from the project root. Run ./build.sh (Linux) or build.bat (Windows) to build and stage the Windows DLL before running HEMTT.");
    }

    let destination = HEMTT_OUT.join(dll_name);
    if !source.copy(destination) {
        fatal("Failed to copy " + dll_name + " to the mod root.");
    }
    if !destination.is_file() {
        fatal(dll_name + " is missing from the built mod root.");
    }
    print("Windows extension " + dll_name + " staged at the mod root.");
}
