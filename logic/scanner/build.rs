fn main() {
    let lowlevel_src = "../../lowlevel/src";
    let lowlevel_include = "../../lowlevel/include";

    cc::Build::new()
        .include(lowlevel_include)
        .file(format!("{lowlevel_src}/interfaces.c"))
        .file(format!("{lowlevel_src}/arp.c"))
        .file(format!("{lowlevel_src}/packet_capture.c"))
        .file(format!("{lowlevel_src}/sockets.c"))
        .file(format!("{lowlevel_src}/syscalls.c"))
        .flag_if_supported("-Wno-unused-parameter")
        .warnings(true)
        .compile("netcore");

    println!("cargo:rustc-link-lib=dylib=pcap");

    println!("cargo:rerun-if-changed={lowlevel_src}");
    println!("cargo:rerun-if-changed={lowlevel_include}");
}
