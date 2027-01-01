use std::{env, fs, path::PathBuf, process::Command};
fn word(v: &mut Vec<u8>, x: u16) {
    v.extend(x.to_le_bytes());
}
fn dword(v: &mut Vec<u8>, x: u32) {
    v.extend(x.to_le_bytes());
}
fn resource(v: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    while v.len() % 4 != 0 {
        v.push(0);
    }
    dword(v, data.len() as u32);
    dword(v, 32);
    word(v, 0xffff);
    word(v, kind);
    word(v, 0xffff);
    word(v, id);
    dword(v, 0);
    word(v, 0x0030);
    word(v, 0x0409);
    dword(v, 0);
    dword(v, 0);
    v.extend(data);
}
fn main() {
    println!("cargo:rerun-if-changed=app.ico");
    println!("cargo:rerun-if-changed=app.manifest");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut resources = Vec::new();
    resource(&mut resources, 0, 0, &[]);
    resource(&mut resources, 24, 1, &fs::read("app.manifest").unwrap());
    let icon = fs::read("app.ico").unwrap();
    let n = u16::from_le_bytes(icon[4..6].try_into().unwrap());
    let mut group = icon[..6].to_vec();
    for i in 0..n as usize {
        let e = &icon[6 + i * 16..22 + i * 16];
        let len = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
        group.extend(&e[..12]);
        word(&mut group, (i + 1) as u16);
        resource(
            &mut resources,
            3,
            (i + 1) as u16,
            &icon[offset..offset + len],
        );
    }
    resource(&mut resources, 14, 1, &group);
    let res = out.join("kausshair.res");
    fs::write(&res, resources).unwrap();
    if env::var("TARGET").unwrap().ends_with("msvc") {
        println!("cargo:rustc-link-arg={}", res.display());
    } else {
        let obj = out.join("kausshair-resource.o");
        let tool = env::var_os("WINDRES").unwrap_or("windres.exe".into());
        let status = Command::new(tool)
            .args(["-J", "res", "-O", "coff", "-F", "pe-x86-64"])
            .arg(&res)
            .arg(&obj)
            .status()
            .expect("MinGW windres is required for the GNU build");
        assert!(status.success(), "Could not compile Windows resources");
        println!("cargo:rustc-link-arg={}", obj.display());
    }
}
