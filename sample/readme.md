# PeLite sample DLL

The DLL combines an example text-report library with the C++ inheritance fixture.
The `SampleCheckInheritance` export exercises RTTI and virtual dispatch, upcasts,
downcasts, cross-casts, and shared and repeated bases.

| Build | Output | Architecture-specific features |
| --- | --- | --- |
| x86 | `bin/sample.dll` | PE32, HIGHLOW relocations, SafeSEH |
| x64 | `bin/sample64.dll` | PE32+, DIR64 relocations, unwind information, CET and EH continuation metadata |

Both images have Control Flow Guard, a Rich header, a TLS template, compiler and
user TLS callbacks, C++ RTTI and typed exceptions, SEH, and CodeView, PGO, VC
feature, and reproducible-build debug records. They have named, ordinal, and delay-load
imports, plus sparse exports with aliases, forwarders, ordinal-only entries,
data, and a mangled C++ name. `SampleFixtureDescriptor` lives in `.sample`, a
read-only section with relocatable pointers. `SampleScratchPage` is an export
in the zero-filled part of `.data`.

Resources include a manifest, translated version strings, standard and extended
dialogs, an icon with DIB and PNG frames, a cursor, a bitmap, a menu,
accelerators, a message table, HTML, and custom JSON and raw data. The English
and French message tables are also used by the `SampleStatusMessage` export.
Each DLL has a SHA-256 Authenticode signature with page hashes and a
nested SHA-384 signature under a self-signed test certificate.

## Build the DLL

CMake 3.26 or later builds for the selected MSVC architecture. On Windows, run
from an MSVC Native Tools prompt with Ninja, the Windows SDK, Python 3, OpenSSL,
and `osslsigncode` available. From an x64 prompt in the pelite repository root:

```sh
cmake -S sample -B sample/target/msvc-x64 -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build sample/target/msvc-x64
cmake --install sample/target/msvc-x64 --component Native --prefix sample
```

For x86, run the same commands from an x86 prompt with `sample/target/msvc-x86`
as the build directory.

Use `-DPELITE_SAMPLE_SIGN=OFF` to build an unsigned fixture without the signer
tools. A signed build verifies both signatures against a temporary test
certificate. The signing identity is regenerated when the DLL is rebuilt.

On Linux, `build/wine.sh` builds both architectures using Ninja, Wine with its
default `Z:` drive mapping, the x64-hosted MSVC tools, and the specified SDK.
The supplied fixtures were built with MSVC 14.36 and Windows SDK 10.0.22000.0:

```sh
bash sample/build/wine.sh /path/to/MSVC/14.36.32532 '/path/to/Windows Kits/10' 10.0.22000.0
```

Its optional fourth argument sets the output directory and defaults to
`sample/bin`. Set `OSSLSIGNCODE` to use a signer outside `PATH`.

Before signing, the builder rewrites the `htons` forwarder to its equivalent
ordinal target, `WS2_32.#9`. It also updates the x86 load-configuration entry
from MSVC's 64-byte compatibility size to the full structure size so PeLite
can read the SafeSEH table and Guard CF fields.

## Inspect the DLL

```sh
pelite-cli inspect sample/bin/sample64.dll --load-config --tls
pelite-cli inspect sample/bin/sample.dll --load-config
pelite-cli re msvc rtti sample/bin/sample64.dll --demangle
pelite-cli resources tree sample/bin/sample64.dll
```

The CLI RTTI snapshot tests read both DLLs directly. Refresh the snapshots after
rebuilding the fixtures:

```sh
UPDATE_SNAPSHOTS=1 cargo test -p pelite-cli --test snapshot msvc::rtti
```

In RTTI output, `fixture::Diamond` has two `Root` subobjects,
`fixture::VirtualDiamond` shares one virtual `Root`, and `fixture::Mixed`
contains both kinds. `fixture::Plain` has no vtable and appears in the
`fixture::WithPlain` hierarchy.

PeLite UI ships a copy of `sample64.dll` in `dist/examples`. Copy the rebuilt DLL
there to refresh the browser example.
