"""Finalize fixture metadata in the MSVC image before Authenticode signing."""

import argparse
from pathlib import Path
from struct import Struct
import subprocess
from tempfile import TemporaryDirectory


WORD = Struct("<H")
DWORD = Struct("<I")
DATA_DIRECTORY = Struct("<II")
SECTION_RANGE = Struct("<IIII")
LOAD_CONFIG_DIRECTORY = 10
PE32_LOAD_CONFIG_COMPAT_SIZE = 64
HTONS_FORWARDER = b"WS2_32.htons\0"
HTONS_ORDINAL_FORWARDER = b"WS2_32.#9\0"


def file_range(image, sections, section_count, rva):
    for index in range(section_count):
        section = sections + index * 40
        virtual_size, start_rva, raw_size, raw_start = SECTION_RANGE.unpack_from(image, section + 8)
        relative = rva - start_rva
        backed_size = min(virtual_size, raw_size, len(image) - raw_start)
        if 0 <= relative < backed_size:
            return raw_start + relative, backed_size - relative
    raise ValueError(f"Missing file data for RVA {rva:#x}")


def finalize(image):
    pe_offset, = DWORD.unpack_from(image, 0x3C)
    coff = pe_offset + 4
    optional = coff + 20
    optional_size, = WORD.unpack_from(image, coff + 16)
    section_count, = WORD.unpack_from(image, coff + 2)
    magic, = WORD.unpack_from(image, optional)
    if image[:2] != b"MZ" or image[pe_offset:coff] != b"PE\0\0" or magic not in (0x10B, 0x20B):
        raise ValueError("Expected a PE32 or PE32+ image")
    sections = optional + optional_size
    directories = optional + (96 if magic == 0x10B else 112)

    def directory_offset(index):
        offset = directories + index * DATA_DIRECTORY.size
        if offset + DATA_DIRECTORY.size > sections:
            raise ValueError(f"Missing PE data directory {index}")
        return offset

    export_rva, export_size = DATA_DIRECTORY.unpack_from(image, directory_offset(0))
    export_start, backed_size = file_range(image, sections, section_count, export_rva)
    if not 0 < export_size <= backed_size:
        raise ValueError("The PE export directory must be file-backed")

    # MSVC 14.36 can reject this ordinal forwarder when linking the C++ DLL.
    # The same function is exported by WS2_32 as both htons and ordinal 9.
    exports = image[export_start:export_start + export_size]
    if exports.count(HTONS_FORWARDER) != 1:
        raise ValueError("Expected one htons forwarder in the exported data")
    offset = export_start + exports.index(HTONS_FORWARDER)
    image[offset:offset + len(HTONS_FORWARDER)] = HTONS_ORDINAL_FORWARDER.ljust(len(HTONS_FORWARDER), b"\0")

    if magic == 0x10B:
        directory = directory_offset(LOAD_CONFIG_DIRECTORY)
        rva, directory_size = DATA_DIRECTORY.unpack_from(image, directory)
        start, backed_size = file_range(image, sections, section_count, rva)
        if backed_size < DWORD.size:
            raise ValueError("Missing PE32 load configuration size")
        size, = DWORD.unpack_from(image, start)
        if size < 72 or size > backed_size:
            raise ValueError("Load configuration structure must be file-backed and include SafeSEH fields")
        if directory_size not in (PE32_LOAD_CONFIG_COMPAT_SIZE, size):
            raise ValueError("Unexpected size in PE32 load configuration directory entry")
        DATA_DIRECTORY.pack_into(image, directory, rva, size)


def sign(dll, signed, openssl, osslsigncode):
    certificate = dll.parent / "fixture-cert.pem"
    key = dll.parent / "fixture-key.pem"
    result = subprocess.run([
        openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-sha256", "-days", "3650",
        "-subj", "/O=PeLite UI/CN=PeLite Sample Fixture Signing",
        "-addext", "basicConstraints=critical,CA:FALSE",
        "-addext", "keyUsage=critical,digitalSignature",
        "-addext", "extendedKeyUsage=codeSigning",
        "-keyout", key, "-out", certificate,
    ], capture_output=True, text=True)
    if result.returncode:
        raise SystemExit(result.stderr)

    signing = [osslsigncode, "sign", "-certs", certificate, "-key", key, "-n", "PeLite Sample Library"]
    primary = dll.parent / "primary.dll"
    subprocess.run(signing + ["-h", "sha256", "-ph", "-in", dll, "-out", primary], check=True)
    subprocess.run(signing + ["-h", "sha384", "-nest", "-in", primary, "-out", signed], check=True)
    subprocess.run([osslsigncode, "verify", "-CAfile", certificate, "-in", signed], check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("linked_image", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--sign", nargs=2, metavar=("OPENSSL", "OSSLSIGNCODE"))
    args = parser.parse_args()

    image = bytearray(args.linked_image.read_bytes())
    finalize(image)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=args.output.parent) as temporary:
        dll = Path(temporary) / args.output.name
        dll.write_bytes(image)
        if args.sign:
            signed = dll.with_name("signed.dll")
            sign(dll, signed, *args.sign)
            signed.replace(args.output)
        else:
            dll.replace(args.output)


if __name__ == "__main__":
    main()
