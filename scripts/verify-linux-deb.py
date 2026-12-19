#!/usr/bin/env python3
"""Read a finished DEB without installing it or executing its payload."""
from email.parser import Parser
from io import BytesIO
from pathlib import Path
import re
import struct
import subprocess
import sys
import tarfile

APP = "TianCaiSpaceHub"
PKG = "tiancaispacehub"
MACHINES = {
    "amd64": ("Advanced Micro Devices X86-64", "/lib64/ld-linux-x86-64.so.2"),
    "arm64": ("AArch64", "/lib/ld-linux-aarch64.so.1"),
}
ABI_LIMITS = {"GLIBC": (2, 28), "GLIBCXX": (3, 4, 25), "CXXABI": (1, 3, 11)}


def require(predicate, message):
    if not predicate:
        raise SystemExit(message)


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def check_elf(arch, headers, versions):
    machine, loader = MACHINES[arch]
    for key, value in (("Class", "ELF64"), ("Data", "2's complement, little endian"), ("Machine", machine)):
        require(re.search(r"^\s*" + key + r":\s*" + re.escape(value) + r"\s*$", headers, re.M),
                "Unexpected ELF {} for {}".format(key, arch))
    require("Requesting program interpreter: " + loader + "]" in headers, "Wrong ELF loader")
    require("libjpeg.so.62" not in headers, "Unexpected direct dependency on libjpeg.so.62")
    require(" (RPATH)" not in headers and " (RUNPATH)" not in headers, "Unexpected library search path")
    for abi, limit in ABI_LIMITS.items():
        names = re.findall(r"\bName: " + abi + r"_(\S+)", versions)
        require(names, "No {} ABI information".format(abi))
        for name in names:
            require(re.fullmatch(r"\d+(?:\.\d+)*", name) and tuple(map(int, name.split("."))) <= limit,
                    "Unsupported ABI: {}_{}".format(abi, name))


def check_archive(deb, part, expected):
    data = subprocess.check_output(["dpkg-deb", "--" + part + "-tarfile", deb])
    with tarfile.open(fileobj=BytesIO(data)) as archive:
        for entry in archive:
            name = entry.name[2:] if entry.name.startswith("./") else entry.name
            require(entry.uid == entry.gid == 0, "Non-root owner: " + name)
            if entry.isdir():
                require(entry.mode == 0o755, "Unexpected directory mode: " + name)
                continue
            require(entry.isfile() and name in expected, "Unexpected file: " + name)
            mode, source = expected.pop(name)
            require(entry.mode == mode, "Incorrect mode: " + name)
            if source is not None:
                content = source.read_bytes() if isinstance(source, Path) else source
                require(archive.extractfile(entry).read() == content, "Payload mismatch: " + name)
    require(not expected, "Missing files: " + str(list(expected)))


def main(deb, program, version, target, arch):
    require(target in {"Kylin-V10", "UOS-V20"}, "Unsupported target")
    require(arch in MACHINES and output("dpkg", "--print-architecture") == arch, "Wrong native arch")
    require(deb.name == f"{APP}-{version}-{target}-{arch}.deb", "Mislabelled filename")
    fields = Parser().parsestr(output("dpkg-deb", "--field", deb))
    for key, expected in {"Package": PKG, "Version": version, "Architecture": arch,
                          "X-TianCai-Target": target}.items():
        require(fields.get_all(key) == [expected], "Wrong DEB field: " + key)
    require(target in fields["Description"] and arch in fields["Description"], "Wrong desktop label")

    depends = fields["Depends"]
    names = {part.strip().split()[0] for part in depends.split(",")}
    for package in ("libc6", "libstdc++6", "libgtk-3-0", "libwebkit2gtk-4.0-37",
                    "libsecret-tools", "xdg-utils", "lsof", "procps"):
        require(package in names, "Missing dependency: " + package)
    # Check every declared version against installed baseline packages, not the host runner.
    subprocess.run(["dpkg-checkbuilddeps", "-d", depends, program.parent / "debian/control"], check=True)

    template = Path("packaging/linux/preinst.in").read_bytes()
    guard = template.replace(b"@SYSTEM@", target.encode()).replace(b"@ARCH@", arch.encode())
    check_archive(deb, "ctrl", {"control": (0o644, None), "preinst": (0o755, guard)})
    subprocess.run(["sh", "-n"], input=guard, check=True)

    desktop = Path("packaging/linux/TianCaiSpaceHub-deb.desktop")
    icon = Path("packaging/icons/dolphin-rounded-256.png")
    doc = "usr/share/doc/" + PKG
    check_archive(deb, "fsys", {
        f"usr/bin/{APP}": (0o755, program),
        f"usr/share/applications/{PKG}.desktop": (0o644, desktop),
        f"usr/share/icons/hicolor/256x256/apps/{PKG}.png": (0o644, icon),
        f"{doc}/copyright": (0o644, Path("LICENSE")),
        f"{doc}/README.md": (0o644, Path("README.md")),
        f"{doc}/THIRD_PARTY_NOTICES.md": (0o644, Path("THIRD_PARTY_NOTICES.md")),
        f"{doc}/libjpeg-turbo.copyright": (0o644, Path("/usr/share/doc/libjpeg62-turbo/copyright")),
    })
    subprocess.run(["desktop-file-validate", desktop], check=True)
    launcher = desktop.read_text(encoding="utf-8").splitlines()
    require(f"Exec=/usr/bin/{APP} gui" in launcher and f"Icon={PKG}" in launcher, "Broken launcher")
    png = icon.read_bytes()
    require(png.startswith(b"\x89PNG\r\n\x1a\n") and struct.unpack(">II", png[16:24]) == (256, 256),
            "Unexpected icon format or size")
    check_elf(arch, output("readelf", "-W", "-h", "-l", "-d", program),
              output("readelf", "-W", "--version-info", program))
    print(f"Verified {deb.name}: {depends}")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]), *sys.argv[3:])
