/*!
Image structures as defined by Windows.

No attempt is made to abstract over endianness.

Sources:

* [winnt.h](https://source.winehq.org/source/include/winnt.h), ctrl-f `IMAGE_DOS_HEADER`
* [ImageHlp Structures](https://msdn.microsoft.com/en-us/library/windows/desktop/ms680198.aspx)
* [Peering Inside the PE: A Tour of the Win32 Portable Executable File Format](https://msdn.microsoft.com/en-us/library/ms809762.aspx)

*/

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![cfg_attr(rustfmt, rustfmt::skip)]

use core::fmt;

use crate::Pod;

#[cfg(windows)]
unsafe extern "C" {
	static __ImageBase: IMAGE_DOS_HEADER;
}

/// Returns the base address of the module this code is linked with.
///
/// This uses a linker pseudovariable and is only available on windows targets.
#[cfg(windows)]
#[inline]
pub fn image_base() -> &'static IMAGE_DOS_HEADER {
	unsafe { &__ImageBase }
}

//----------------------------------------------------------------

pub const IMAGE_DOS_SIGNATURE: u16 = 0x5A4D;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_DOS_HEADER {
	pub e_magic: u16,
	pub e_cblp: u16,
	pub e_cp: u16,
	pub e_crlc: u16,
	pub e_cparhdr: u16,
	pub e_minalloc: u16,
	pub e_maxalloc: u16,
	pub e_ss: u16,
	pub e_sp: u16,
	pub e_csum: u16,
	pub e_ip: u16,
	pub e_cs: u16,
	pub e_lfarlc: u16,
	pub e_ovno: u16,
	pub e_res: [u16; 4],
	pub e_oemid: u16,
	pub e_oeminfo: u16,
	pub e_res2: [u16; 10],
	pub e_lfanew: u32,
}

//----------------------------------------------------------------

pub const IMAGE_FILE_MACHINE_I386: u16  = 0x014c;
pub const IMAGE_FILE_MACHINE_IA64: u16  = 0x0200;
pub const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
pub const IMAGE_FILE_MACHINE_ARM64: u16 = 0xaa64;

pub const IMAGE_FILE_RELOCS_STRIPPED: u16         = 0x0001;
pub const IMAGE_FILE_EXECUTABLE_IMAGE: u16        = 0x0002;
pub const IMAGE_FILE_LINE_NUMS_STRIPPED: u16      = 0x0004;
pub const IMAGE_FILE_LOCAL_SYMS_STRIPPED: u16     = 0x0008;
pub const IMAGE_FILE_AGGRESIVE_WS_TRIM: u16       = 0x0010;
pub const IMAGE_FILE_LARGE_ADDRESS_AWARE: u16     = 0x0020;
pub(crate) const IMAGE_FILE_6: u16                = 0x0040;
pub const IMAGE_FILE_BYTES_REVERSED_LO: u16       = 0x0080;
pub const IMAGE_FILE_32BIT_MACHINE: u16           = 0x0100;
pub const IMAGE_FILE_DEBUG_STRIPPED: u16          = 0x0200;
pub const IMAGE_FILE_REMOVABLE_RUN_FROM_SWAP: u16 = 0x0400;
pub const IMAGE_FILE_NET_RUN_FROM_SWAP: u16       = 0x0800;
pub const IMAGE_FILE_SYSTEM: u16                  = 0x1000;
pub const IMAGE_FILE_DLL: u16                     = 0x2000;
pub const IMAGE_FILE_UP_SYSTEM_ONLY: u16          = 0x4000;
pub const IMAGE_FILE_BYTES_REVERSED_HI: u16       = 0x8000;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_FILE_HEADER {
	pub Machine: u16,
	pub NumberOfSections: u16,
	pub TimeDateStamp: u32,
	pub PointerToSymbolTable: u32,
	pub NumberOfSymbols: u32,
	pub SizeOfOptionalHeader: u16,
	pub Characteristics: u16,
}

//----------------------------------------------------------------

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_DATA_DIRECTORY {
	pub VirtualAddress: u32,
	pub Size: u32,
}

pub const IMAGE_DIRECTORY_ENTRY_EXPORT: usize         = 0;
pub const IMAGE_DIRECTORY_ENTRY_IMPORT: usize         = 1;
pub const IMAGE_DIRECTORY_ENTRY_RESOURCE: usize       = 2;
pub const IMAGE_DIRECTORY_ENTRY_EXCEPTION: usize      = 3;
pub const IMAGE_DIRECTORY_ENTRY_SECURITY: usize       = 4;
pub const IMAGE_DIRECTORY_ENTRY_BASERELOC: usize      = 5;
pub const IMAGE_DIRECTORY_ENTRY_DEBUG: usize          = 6;
pub const IMAGE_DIRECTORY_ENTRY_ARCHITECTURE: usize   = 7;
pub const IMAGE_DIRECTORY_ENTRY_GLOBALPTR: usize      = 8;
pub const IMAGE_DIRECTORY_ENTRY_TLS: usize            = 9;
pub const IMAGE_DIRECTORY_ENTRY_LOAD_CONFIG: usize    = 10;
pub const IMAGE_DIRECTORY_ENTRY_BOUND_IMPORT: usize   = 11;
pub const IMAGE_DIRECTORY_ENTRY_IAT: usize            = 12;
pub const IMAGE_DIRECTORY_ENTRY_DELAY_IMPORT: usize   = 13;
pub const IMAGE_DIRECTORY_ENTRY_COM_DESCRIPTOR: usize = 14;

pub const IMAGE_NUMBEROF_DIRECTORY_ENTRIES: usize   = 16;

//----------------------------------------------------------------

/// Common Language Runtime header, shared by PE32 and PE32+ images.
///
/// Located by [`IMAGE_DIRECTORY_ENTRY_COM_DESCRIPTOR`]. See
/// [corhdr.h](https://github.com/dotnet/runtime/blob/main/src/coreclr/inc/corhdr.h).
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_COR20_HEADER {
	pub cb: u32,
	pub MajorRuntimeVersion: u16,
	pub MinorRuntimeVersion: u16,
	pub MetaData: IMAGE_DATA_DIRECTORY,
	pub Flags: u32,
	/// Managed entry point token, or a native entry point RVA when
	/// [`COMIMAGE_FLAGS_NATIVE_ENTRYPOINT`] is set.
	pub EntryPointToken: u32,
	pub Resources: IMAGE_DATA_DIRECTORY,
	pub StrongNameSignature: IMAGE_DATA_DIRECTORY,
	pub CodeManagerTable: IMAGE_DATA_DIRECTORY,
	pub VTableFixups: IMAGE_DATA_DIRECTORY,
	pub ExportAddressTableJumps: IMAGE_DATA_DIRECTORY,
	pub ManagedNativeHeader: IMAGE_DATA_DIRECTORY,
}

pub const COMIMAGE_FLAGS_ILONLY: u32            = 0x00000001;
pub const COMIMAGE_FLAGS_32BITREQUIRED: u32     = 0x00000002;
pub const COMIMAGE_FLAGS_IL_LIBRARY: u32        = 0x00000004;
pub const COMIMAGE_FLAGS_STRONGNAMESIGNED: u32  = 0x00000008;
pub const COMIMAGE_FLAGS_NATIVE_ENTRYPOINT: u32 = 0x00000010;
pub const COMIMAGE_FLAGS_TRACKDEBUGDATA: u32   = 0x00010000;
pub const COMIMAGE_FLAGS_32BITPREFERRED: u32    = 0x00020000;

/// Metadata root signature (`BSJB`), ECMA-335 II.24.2.1.
pub const CLR_METADATA_SIGNATURE: u32 = 0x424A5342;

/// Fixed prefix of a metadata root; followed by `VersionLength` version bytes.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct CLR_METADATA_ROOT {
	pub Signature: u32,
	pub MajorVersion: u16,
	pub MinorVersion: u16,
	pub Reserved: u32,
	pub VersionLength: u32,
}

/// Metadata storage header, following the padded version string.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct CLR_METADATA_STORAGE_HEADER {
	pub Flags: u16,
	pub Streams: u16,
}

/// Fixed prefix of a stream header; followed by its padded, nul-terminated name.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct CLR_METADATA_STREAM_HEADER {
	/// Byte offset relative to the metadata root, not a PE RVA.
	pub Offset: u32,
	pub Size: u32,
}

/// Fixed prefix of a metadata tables stream (`#~` or `#-`).
///
/// The stream is four-byte aligned; `U64` preserves borrowed access to masks
/// which need not be eight-byte aligned.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct CLR_METADATA_TABLES_HEADER {
	pub Reserved: u32,
	pub MajorVersion: u8,
	pub MinorVersion: u8,
	pub HeapSizes: u8,
	pub Reserved2: u8,
	pub Valid: U64,
	pub Sorted: U64,
}

pub const CLR_HEAP_LARGE_STRINGS: u8 = 0x01;
pub const CLR_HEAP_LARGE_GUID: u8    = 0x02;
pub const CLR_HEAP_LARGE_BLOB: u8    = 0x04;

//----------------------------------------------------------------

// Helper struct, makes serialization nicer
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[repr(C)]
pub struct IMAGE_VERSION<T> {
	pub Major: T,
	pub Minor: T,
}
#[cfg(feature = "serde")]
impl<T: fmt::Display + serde::Serialize> serde::Serialize for IMAGE_VERSION<T> {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
		if serializer.is_human_readable() {
			serializer.collect_str(self)
		}
		else {
			use serde::ser::SerializeStruct;
			let mut state = serializer.serialize_struct("IMAGE_VERSION", 2)?;
			state.serialize_field("Major", &self.Major)?;
			state.serialize_field("Minor", &self.Minor)?;
			state.end()
		}
	}
}
impl<T: fmt::Display> fmt::Debug for IMAGE_VERSION<T> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "\"{}.{}\"", self.Major, self.Minor)
	}
}
impl<T: fmt::Display> fmt::Display for IMAGE_VERSION<T> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "{}.{}", self.Major, self.Minor)
	}
}

/// A 16-bit image value stored with byte alignment.
///
/// Some PE structures may not be naturally aligned. Representing their 16-bit
/// members this way preserves the image layout without making the whole
/// containing structure packed (and consequently awkward to borrow from).
#[derive(Copy, Clone, Default, Eq, PartialEq, Ord, PartialOrd)]
#[repr(transparent)]
pub struct U16(pub [u8; 2]);
impl U16 {
	#[inline]
	pub const fn new(value: u16) -> U16 {
		U16(value.to_ne_bytes())
	}
	#[inline]
	pub const fn get(self) -> u16 {
		u16::from_ne_bytes(self.0)
	}
	#[inline]
	pub fn set(&mut self, value: u16) {
		*self = U16::new(value);
	}
}
impl From<u16> for U16 {
	#[inline]
	fn from(value: u16) -> U16 {
		U16::new(value)
	}
}
impl From<U16> for u16 {
	#[inline]
	fn from(value: U16) -> u16 {
		value.get()
	}
}
impl fmt::Debug for U16 {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		self.get().fmt(f)
	}
}
#[cfg(feature = "serde")]
impl serde::Serialize for U16 {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
		serializer.serialize_u16(self.get())
	}
}

/// A 32-bit image value stored with byte alignment.
///
/// Some PE structures may not be naturally aligned. Representing their 32-bit
/// members this way preserves the image layout without making the whole
/// containing structure packed (and consequently awkward to borrow from).
#[derive(Copy, Clone, Default, Eq, PartialEq, Ord, PartialOrd)]
#[repr(transparent)]
pub struct U32(pub [u8; 4]);
impl U32 {
	#[inline]
	pub const fn new(value: u32) -> U32 {
		U32(value.to_ne_bytes())
	}
	#[inline]
	pub const fn get(self) -> u32 {
		u32::from_ne_bytes(self.0)
	}
	#[inline]
	pub fn set(&mut self, value: u32) {
		*self = U32::new(value);
	}
}
impl From<u32> for U32 {
	#[inline]
	fn from(value: u32) -> U32 {
		U32::new(value)
	}
}
impl From<U32> for u32 {
	#[inline]
	fn from(value: U32) -> u32 {
		value.get()
	}
}
impl fmt::Debug for U32 {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		self.get().fmt(f)
	}
}
#[cfg(feature = "serde")]
impl serde::Serialize for U32 {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
		serializer.serialize_u32(self.get())
	}
}

/// A 64-bit image value stored with byte alignment.
///
/// Some PE structures may not be naturally aligned. Representing their 64-bit
/// members this way preserves the image layout without making the whole
/// containing structure packed (and consequently awkward to borrow from).
#[derive(Copy, Clone, Default, Eq, PartialEq, Ord, PartialOrd)]
#[repr(transparent)]
pub struct U64(pub [u8; 8]);
impl U64 {
	#[inline]
	pub const fn new(value: u64) -> U64 {
		U64(value.to_ne_bytes())
	}
	#[inline]
	pub const fn get(self) -> u64 {
		u64::from_ne_bytes(self.0)
	}
	#[inline]
	pub fn set(&mut self, value: u64) {
		*self = U64::new(value);
	}
}
impl From<u64> for U64 {
	#[inline]
	fn from(value: u64) -> U64 {
		U64::new(value)
	}
}
impl From<U64> for u64 {
	#[inline]
	fn from(value: U64) -> u64 {
		value.get()
	}
}
impl fmt::Debug for U64 {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		self.get().fmt(f)
	}
}
#[cfg(feature = "serde")]
impl serde::Serialize for U64 {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
		serializer.serialize_u64(self.get())
	}
}

//----------------------------------------------------------------

pub const IMAGE_NT_OPTIONAL_HDR32_MAGIC: u16 = 0x10b;
pub const IMAGE_NT_OPTIONAL_HDR64_MAGIC: u16 = 0x20b;
pub const IMAGE_ROM_OPTIONAL_HDR_MAGIC: u16  = 0x107;

pub const IMAGE_SUBSYSTEM_UNKNOWN: u16                  = 0;
pub const IMAGE_SUBSYSTEM_NATIVE: u16                   = 1;
pub const IMAGE_SUBSYSTEM_WINDOWS_GUI: u16              = 2;
pub const IMAGE_SUBSYSTEM_WINDOWS_CUI: u16              = 3;
pub const IMAGE_SUBSYSTEM_OS2_CUI: u16                  = 5;
pub const IMAGE_SUBSYSTEM_POSIX_CUI: u16                = 7;
pub const IMAGE_SUBSYSTEM_NATIVE_WINDOWS: u16           = 8;
pub const IMAGE_SUBSYSTEM_WINDOWS_CE_GUI: u16           = 9;
pub const IMAGE_SUBSYSTEM_EFI_APPLICATION: u16          = 10;
pub const IMAGE_SUBSYSTEM_EFI_BOOT_SERVICE_DRIVER: u16  = 11;
pub const IMAGE_SUBSYSTEM_EFI_RUNTIME_DRIVER: u16       = 12;
pub const IMAGE_SUBSYSTEM_EFI_ROM: u16                  = 13;
pub const IMAGE_SUBSYSTEM_XBOX: u16                     = 14;
pub const IMAGE_SUBSYSTEM_WINDOWS_BOOT_APPLICATION: u16 = 16;

pub(crate) const IMAGE_DLLCHARACTERISTICS_0: u16              = 0x0001;
pub(crate) const IMAGE_DLLCHARACTERISTICS_1: u16              = 0x0002;
pub(crate) const IMAGE_DLLCHARACTERISTICS_2: u16              = 0x0004;
pub(crate) const IMAGE_DLLCHARACTERISTICS_3: u16              = 0x0008;
pub(crate) const IMAGE_DLLCHARACTERISTICS_4: u16              = 0x0010;
pub const IMAGE_DLLCHARACTERISTICS_HIGH_ENTROPY_VA: u16       = 0x0020;
pub const IMAGE_DLLCHARACTERISTICS_DYNAMIC_BASE: u16          = 0x0040;
pub const IMAGE_DLLCHARACTERISTICS_FORCE_INTEGRITY: u16       = 0x0080;
pub const IMAGE_DLLCHARACTERISTICS_NX_COMPAT: u16             = 0x0100;
pub const IMAGE_DLLCHARACTERISTICS_NO_ISOLATION: u16          = 0x0200;
pub const IMAGE_DLLCHARACTERISTICS_NO_SEH: u16                = 0x0400;
pub const IMAGE_DLLCHARACTERISTICS_NO_BIND: u16               = 0x0800;
pub const IMAGE_DLLCHARACTERISTICS_APPCONTAINER: u16          = 0x1000;
pub const IMAGE_DLLCHARACTERISTICS_WDM_DRIVER: u16            = 0x2000;
pub const IMAGE_DLLCHARACTERISTICS_GUARD_CF: u16              = 0x4000;
pub const IMAGE_DLLCHARACTERISTICS_TERMINAL_SERVER_AWARE: u16 = 0x8000;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_OPTIONAL_HEADER32 {
	pub Magic: u16,
	pub LinkerVersion: IMAGE_VERSION<u8>,
	pub SizeOfCode: u32,
	pub SizeOfInitializedData: u32,
	pub SizeOfUninitializedData: u32,
	pub AddressOfEntryPoint: u32,
	pub BaseOfCode: u32,
	pub BaseOfData: u32,
	pub ImageBase: u32,
	pub SectionAlignment: u32,
	pub FileAlignment: u32,
	pub OperatingSystemVersion: IMAGE_VERSION<u16>,
	pub ImageVersion: IMAGE_VERSION<u16>,
	pub SubsystemVersion: IMAGE_VERSION<u16>,
	pub Win32VersionValue: u32,
	pub SizeOfImage: u32,
	pub SizeOfHeaders: u32,
	pub CheckSum: u32,
	pub Subsystem: u16,
	pub DllCharacteristics: u16,
	pub SizeOfStackReserve: u32,
	pub SizeOfStackCommit: u32,
	pub SizeOfHeapReserve: u32,
	pub SizeOfHeapCommit: u32,
	pub LoaderFlags: u32,
	pub NumberOfRvaAndSizes: u32,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub DataDirectory: [IMAGE_DATA_DIRECTORY; 0],
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_OPTIONAL_HEADER64 {
	pub Magic: u16,
	pub LinkerVersion: IMAGE_VERSION<u8>,
	pub SizeOfCode: u32,
	pub SizeOfInitializedData: u32,
	pub SizeOfUninitializedData: u32,
	pub AddressOfEntryPoint: u32,
	pub BaseOfCode: u32,
	pub ImageBase: U64,
	pub SectionAlignment: u32,
	pub FileAlignment: u32,
	pub OperatingSystemVersion: IMAGE_VERSION<u16>,
	pub ImageVersion: IMAGE_VERSION<u16>,
	pub SubsystemVersion: IMAGE_VERSION<u16>,
	pub Win32VersionValue: u32,
	pub SizeOfImage: u32,
	pub SizeOfHeaders: u32,
	pub CheckSum: u32,
	pub Subsystem: u16,
	pub DllCharacteristics: u16,
	pub SizeOfStackReserve: U64,
	pub SizeOfStackCommit: U64,
	pub SizeOfHeapReserve: U64,
	pub SizeOfHeapCommit: U64,
	pub LoaderFlags: u32,
	pub NumberOfRvaAndSizes: u32,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub DataDirectory: [IMAGE_DATA_DIRECTORY; 0],
}

//----------------------------------------------------------------

pub const IMAGE_NT_HEADERS_SIGNATURE: u32 = 0x00004550;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_NT_HEADERS32 {
	pub Signature: u32,
	pub FileHeader: IMAGE_FILE_HEADER,
	pub OptionalHeader: IMAGE_OPTIONAL_HEADER32,
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_NT_HEADERS64 {
	pub Signature: u32,
	pub FileHeader: IMAGE_FILE_HEADER,
	pub OptionalHeader: IMAGE_OPTIONAL_HEADER64,
}

//----------------------------------------------------------------

pub const IMAGE_SIZEOF_SHORT_NAME: usize = 8;

pub(crate) const IMAGE_SCN_0: u32               = 0x00000001;
pub(crate) const IMAGE_SCN_1: u32               = 0x00000002;
pub(crate) const IMAGE_SCN_2: u32               = 0x00000004;
pub const IMAGE_SCN_TYPE_NO_PAD: u32            = 0x00000008;
pub(crate) const IMAGE_SCN_4: u32               = 0x00000010;
pub const IMAGE_SCN_CNT_CODE: u32               = 0x00000020;
pub const IMAGE_SCN_CNT_INITIALIZED_DATA: u32   = 0x00000040;
pub const IMAGE_SCN_CNT_UNINITIALIZED_DATA: u32 = 0x00000080;
pub const IMAGE_SCN_LNK_OTHER: u32              = 0x00000100;
pub const IMAGE_SCN_LNK_INFO: u32               = 0x00000200;
pub(crate) const IMAGE_SCN_10: u32              = 0x00000400;
pub const IMAGE_SCN_LNK_REMOVE: u32             = 0x00000800;
pub const IMAGE_SCN_LNK_COMDAT: u32             = 0x00001000;
pub(crate) const IMAGE_SCN_13: u32              = 0x00002000;
pub const IMAGE_SCN_NO_DEFER_SPEC_EXC: u32      = 0x00004000;
pub const IMAGE_SCN_GPREL: u32                  = 0x00008000;
pub(crate) const IMAGE_SCN_16: u32               = 0x00010000;
pub const IMAGE_SCN_MEM_PURGEABLE: u32          = 0x00020000;
pub const IMAGE_SCN_MEM_LOCKED: u32             = 0x00040000;
pub const IMAGE_SCN_MEM_PRELOAD: u32            = 0x00080000;
pub const IMAGE_SCN_ALIGN_1BYTES: u32           = 0x00100000;
pub const IMAGE_SCN_ALIGN_2BYTES: u32           = 0x00200000;
pub const IMAGE_SCN_ALIGN_4BYTES: u32           = 0x00300000;
pub const IMAGE_SCN_ALIGN_8BYTES: u32           = 0x00400000;
pub const IMAGE_SCN_ALIGN_16BYTES: u32          = 0x00500000;
pub const IMAGE_SCN_ALIGN_32BYTES: u32          = 0x00600000;
pub const IMAGE_SCN_ALIGN_64BYTES: u32          = 0x00700000;
pub const IMAGE_SCN_ALIGN_128BYTES: u32         = 0x00800000;
pub const IMAGE_SCN_ALIGN_256BYTES: u32         = 0x00900000;
pub const IMAGE_SCN_ALIGN_512BYTES: u32         = 0x00A00000;
pub const IMAGE_SCN_ALIGN_1024BYTES: u32        = 0x00B00000;
pub const IMAGE_SCN_ALIGN_2048BYTES: u32        = 0x00C00000;
pub const IMAGE_SCN_ALIGN_4096BYTES: u32        = 0x00D00000;
pub const IMAGE_SCN_ALIGN_8192BYTES: u32        = 0x00E00000;
pub const IMAGE_SCN_LNK_NRELOC_OVFL: u32        = 0x01000000;
pub const IMAGE_SCN_MEM_DISCARDABLE: u32        = 0x02000000;
pub const IMAGE_SCN_MEM_NOT_CACHED: u32         = 0x04000000;
pub const IMAGE_SCN_MEM_NOT_PAGED: u32          = 0x08000000;
pub const IMAGE_SCN_MEM_SHARED: u32             = 0x10000000;
pub const IMAGE_SCN_MEM_EXECUTE: u32            = 0x20000000;
pub const IMAGE_SCN_MEM_READ: u32               = 0x40000000;
pub const IMAGE_SCN_MEM_WRITE: u32              = 0x80000000;

#[derive(Copy, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_SECTION_HEADER {
	#[cfg_attr(feature = "serde", serde(serialize_with = "crate::wrap::sections::serialize_name"))]
	pub Name: [u8; IMAGE_SIZEOF_SHORT_NAME],
	pub VirtualSize: u32,
	pub VirtualAddress: u32,
	pub SizeOfRawData: u32,
	pub PointerToRawData: u32,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub PointerToRelocations: u32,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub PointerToLinenumbers: u32,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub NumberOfRelocations: u16,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub NumberOfLinenumbers: u16,
	pub Characteristics: u32,
}

impl IMAGE_SECTION_HEADER {
	/// Returns whether the section conventionally contains persistent code.
	/// Requires readable, executable, non-discardable memory; writable code is allowed.
	#[inline]
	pub const fn is_code(&self) -> bool {
		const REQUIRED: u32 = IMAGE_SCN_MEM_READ | IMAGE_SCN_MEM_EXECUTE;
		self.Characteristics & (REQUIRED | IMAGE_SCN_MEM_DISCARDABLE) == REQUIRED
	}
	/// Returns whether the section conventionally contains persistent read-only data.
	/// Requires readable, non-discardable memory without write or execute permission.
	#[inline]
	pub const fn is_rdata(&self) -> bool {
		const REQUIRED: u32 = IMAGE_SCN_MEM_READ;
		self.Characteristics & (REQUIRED | IMAGE_SCN_MEM_WRITE | IMAGE_SCN_MEM_EXECUTE | IMAGE_SCN_MEM_DISCARDABLE) == REQUIRED
	}
	/// Returns whether the section conventionally contains persistent writable data.
	/// Requires readable, writable, non-executable, non-discardable memory.
	#[inline]
	pub const fn is_data(&self) -> bool {
		const REQUIRED: u32 = IMAGE_SCN_MEM_READ | IMAGE_SCN_MEM_WRITE;
		self.Characteristics & (REQUIRED | IMAGE_SCN_MEM_EXECUTE | IMAGE_SCN_MEM_DISCARDABLE) == REQUIRED
	}
	/// Returns whether the section has persistent read, write, and execute memory.
	/// Checks memory permissions and excludes discardable sections.
	#[inline]
	pub const fn is_rwx(&self) -> bool {
		const REQUIRED: u32 = IMAGE_SCN_MEM_READ | IMAGE_SCN_MEM_WRITE | IMAGE_SCN_MEM_EXECUTE;
		self.Characteristics & (REQUIRED | IMAGE_SCN_MEM_DISCARDABLE) == REQUIRED
	}
	/// Returns the name as a byte slice.
	#[inline]
	pub fn name_bytes(&self) -> &[u8] {
		crate::util::trimn(&self.Name)
	}
	/// Returns the section name as UTF-8.
	pub fn name(&self) -> core::result::Result<&str, &[u8]> {
		crate::util::parsen(&self.Name)
	}
	/// Returns a formatter for the section name without allocating.
	///
	/// Valid UTF-8 names have trailing NUL bytes removed. Otherwise, all eight bytes
	/// are written as `\xNN` using lowercase hex.
	pub fn name_fmt(&self) -> impl fmt::Display {
		fmt::from_fn(move |f| match self.name() {
			Ok(name) => f.write_str(name),
			Err(bytes) => {
				for byte in bytes {
					write!(f, "\\x{byte:02x}")?;
				}
				Ok(())
			},
		})
	}
	/// Returns the virtual range.
	#[inline]
	pub fn virtual_range(&self) -> core::ops::Range<u32> {
		let start = self.VirtualAddress;
		let end = u32::wrapping_add(self.VirtualAddress, self.VirtualSize);
		start..end
	}
	/// Returns the file range.
	#[inline]
	pub fn file_range(&self) -> core::ops::Range<u32> {
		let start = self.PointerToRawData;
		let end = u32::wrapping_add(self.PointerToRawData, self.SizeOfRawData);
		start..end
	}
}

#[rustfmt::skip]
impl fmt::Debug for IMAGE_SECTION_HEADER {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		let name = self.name();
		let name = match &name {
			Ok(name) => name as &dyn fmt::Debug,
			Err(name) => name as &dyn fmt::Debug,
		};
		let mut f = f.debug_struct("IMAGE_SECTION_HEADER");
		f.field("Name", name);
		f.field("VirtualAddress", &format_args!("{:#x}", self.VirtualAddress));
		f.field("VirtualSize", &format_args!("{:#x}", self.VirtualSize));
		f.field("PointerToRawData", &format_args!("{:#x}", self.PointerToRawData));
		f.field("SizeOfRawData", &format_args!("{:#x}", self.SizeOfRawData));
		if self.PointerToRelocations != 0 || self.NumberOfRelocations != 0 {
			f.field("PointerToRelocations", &format_args!("{:#x}", self.PointerToRelocations));
			f.field("NumberOfRelocations", &self.NumberOfRelocations);
		}
		if self.PointerToLinenumbers != 0 || self.NumberOfLinenumbers != 0 {
			f.field("PointerToLinenumbers", &format_args!("{:#x}", self.PointerToLinenumbers));
			f.field("NumberOfLinenumbers", &self.NumberOfLinenumbers);
		}
		f.field("Characteristics", &format_args!("{:#x}", self.Characteristics));
		f.finish()
	}
}

#[test]
fn formats_section_names() {
	let cases = [
		(*b".text\0\0\0", ".text"),
		(*b"12345678", "12345678"),
		([0; 8], ""),
		(*b"\xc3\xa9\0\0\0\0\0\0", "é"),
		(*b"a\xff\0tail!", "\\x61\\xff\\x00\\x74\\x61\\x69\\x6c\\x21"),
		(*b"\xff\0\0\0\0\0\0\0", "\\xff\\x00\\x00\\x00\\x00\\x00\\x00\\x00"),
	];
	for (name, expected) in cases {
		let mut section: IMAGE_SECTION_HEADER = dataview::zeroed();
		section.Name = name;
		assert_eq!(section.name_fmt().to_string(), expected);
	}
}

//----------------------------------------------------------------

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_EXPORT_DIRECTORY {
	pub Characteristics: u32,
	pub TimeDateStamp: u32,
	pub Version: IMAGE_VERSION<u16>,
	pub Name: u32,
	pub Base: u32,
	pub NumberOfFunctions: u32,
	pub NumberOfNames: u32,
	pub AddressOfFunctions: u32,    // RVA from base of image
	pub AddressOfNames: u32,        // RVA from base of image
	pub AddressOfNameOrdinals: u32, // RVA from base of image
}

//----------------------------------------------------------------

/// Import descriptor.
///
/// Import descriptor tables are not required to be naturally aligned.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_IMPORT_DESCRIPTOR {
	pub OriginalFirstThunk: U32,
	pub TimeDateStamp: U32,
	pub ForwarderChain: U32,
	pub Name: U32,
	pub FirstThunk: U32,
}
impl IMAGE_IMPORT_DESCRIPTOR {
	pub fn is_null(&self) -> bool {
		// This is all that really marks an empty import descriptor
		self.FirstThunk.get() == 0
	}
}

pub const IMAGE_ORDINAL_FLAG32: u32 = 0x80000000;
pub const IMAGE_ORDINAL_FLAG64: u64 = 0x8000000000000000;

//----------------------------------------------------------------

pub const RT_CURSOR: u16       = 1;
pub const RT_BITMAP: u16       = 2;
pub const RT_ICON: u16         = 3;
pub const RT_MENU: u16         = 4;
pub const RT_DIALOG: u16       = 5;
pub const RT_STRING: u16       = 6;
pub const RT_FONTDIR: u16      = 7;
pub const RT_FONT: u16         = 8;
pub const RT_ACCELERATOR: u16  = 9;
pub const RT_RCDATA: u16       = 10;
pub const RT_MESSAGETABLE: u16 = 11;
pub const RT_GROUP_CURSOR: u16 = 12;
pub const RT_GROUP_ICON: u16   = 14;
pub const RT_VERSION: u16      = 16;
pub const RT_DLGINCLUDE: u16   = 17;
pub const RT_PLUGPLAY: u16     = 19;
pub const RT_VXD: u16          = 20;
pub const RT_ANICURSOR: u16    = 21;
pub const RT_ANIICON: u16      = 22;
pub const RT_HTML: u16         = 23;
pub const RT_MANIFEST: u16     = 24;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_RESOURCE_DIRECTORY {
	pub Characteristics: u32,
	pub TimeDateStamp: u32,
	pub Version: IMAGE_VERSION<u16>,
	pub NumberOfNamedEntries: u16,
	pub NumberOfIdEntries: u16,
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_RESOURCE_DIRECTORY_ENTRY {
	// High bit set means the lower 31 bits are an RVA to its name string otherwise this is a 16 bit WORD id
	// Name string is encoded in WORDs and is prefixed with a WORD indicating its length (in WORDs)
	pub Name: u32,
	// High bit set means this is offset points to an IMAGE_RESOURCE_DIRECTORY otherwise an IMAGE_RESOURCE_DATA_ENTRY
	pub Offset: u32,
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_RESOURCE_DATA_ENTRY {
	pub OffsetToData: u32,
	pub Size: u32,
	pub CodePage: u32,
	pub Reserved: u32,
}

//----------------------------------------------------------------

pub const VS_FIXEDFILEINFO_SIGNATURE: u32 = 0xFEEF04BD;

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[repr(C)]
pub struct VS_VERSION {
	pub Minor: u16,
	pub Major: u16,
	pub Build: u16,
	pub Patch: u16,
}
#[cfg(feature = "serde")]
impl serde::Serialize for VS_VERSION {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {
		if serializer.is_human_readable() {
			serializer.collect_str(self)
		}
		else {
			use serde::ser::SerializeStruct;
			let mut state = serializer.serialize_struct("VS_VERSION", 4)?;
			state.serialize_field("Major", &self.Major)?;
			state.serialize_field("Minor", &self.Minor)?;
			state.serialize_field("Patch", &self.Patch)?;
			state.serialize_field("Build", &self.Build)?;
			state.end()
		}
	}
}
impl fmt::Debug for VS_VERSION {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "\"{}.{}.{}.{}\"", self.Major, self.Minor, self.Patch, self.Build)
	}
}
impl fmt::Display for VS_VERSION {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "{}.{}.{}.{}", self.Major, self.Minor, self.Patch, self.Build)
	}
}

#[cfg(feature = "serde")]
fn ser_fixed_file_info_struc_version<S: serde::Serializer>(&version: &u32, serializer: S) -> core::result::Result<S::Ok, S::Error> {
	let version = IMAGE_VERSION {
		Major: (version >> 16) as u16,
		Minor: (version & 0xffff) as u16,
	};
	serde::Serialize::serialize(&version, serializer)
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct VS_FIXEDFILEINFO {
	pub dwSignature: u32,
	#[cfg_attr(feature = "serde", serde(serialize_with = "ser_fixed_file_info_struc_version"))]
	pub dwStrucVersion: u32,
	pub dwFileVersion: VS_VERSION,
	pub dwProductVersion: VS_VERSION,
	pub dwFileFlagsMask: u32,
	pub dwFileFlags: u32,
	pub dwFileOS: u32,
	pub dwFileType: u32,
	pub dwFileSubtype: u32,
	pub dwFileDateMS: u32,
	pub dwFileDateLS: u32,
}

//----------------------------------------------------------------
// Sourced from <Windows.h>

pub const IMAGE_REL_BASED_ABSOLUTE: u8 = 0;
pub const IMAGE_REL_BASED_HIGH: u8 = 1;
pub const IMAGE_REL_BASED_LOW: u8 = 2;
pub const IMAGE_REL_BASED_HIGHLOW: u8 = 3;
pub const IMAGE_REL_BASED_HIGHADJ: u8 = 4;
pub const IMAGE_REL_BASED_MACHINE_SPECIFIC_5: u8 = 5;
pub const IMAGE_REL_BASED_RESERVED: u8 = 6;
pub const IMAGE_REL_BASED_MACHINE_SPECIFIC_7: u8 = 7;
pub const IMAGE_REL_BASED_MACHINE_SPECIFIC_8: u8 = 8;
pub const IMAGE_REL_BASED_MACHINE_SPECIFIC_9: u8 = 9;
pub const IMAGE_REL_BASED_DIR64: u8 = 10;

pub const IMAGE_REL_BASED_IA64IMM64: u8 = 9;

pub const IMAGE_REL_BASED_MIPSJMPADDR: u8 = 5;
pub const IMAGE_REL_BASED_MIPSJMPADDR16: u8 = 9;

pub const IMAGE_REL_BASED_ARM_MOV32: u8 = 5;
pub const IMAGE_REL_BASED_THUMB_MOV32: u8 = 7;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_BASE_RELOCATION {
	pub VirtualAddress: u32,
	pub SizeOfBlock: u32,
}

//----------------------------------------------------------------

// Define each directory layout and its serialized field offsets together.
macro_rules! load_config_directory {
	($name:ident, $offsets:ident { $($field:ident: $ty:ty,)* }) => {
		#[derive(Copy, Clone, Debug)]
		#[cfg_attr(feature = "serde", derive(serde::Serialize))]
		#[repr(C)]
		pub struct $name {
			$(pub $field: $ty,)*
		}

		#[cfg(feature = "serde")]
		#[derive(serde::Serialize)]
		pub(crate) struct $offsets {
			$($field: u16,)*
		}

		#[cfg(feature = "serde")]
		impl $name {
			pub(crate) const FIELD_OFFSETS: $offsets = $offsets {
				$($field: {
					let offset = core::mem::offset_of!(Self, $field);
					assert!(offset <= u16::MAX as usize);
					offset as u16
				},)*
			};
		}
	};
}

load_config_directory! {
	IMAGE_LOAD_CONFIG_DIRECTORY32, LoadConfigOffsets32 {
		Size: u32,
		TimeDateStamp: u32,
		Version: IMAGE_VERSION<u16>,
		GlobalFlagsClear: u32,
		GlobalFlagsSet: u32,
		CriticalSectionDefaultTimeout: u32,
		DeCommitFreeBlockThreshold: u32,
		DeCommitTotalFreeThreshold: u32,
		LockPrefixTable: u32,
		MaximumAllocationSize: u32,
		VirtualMemoryThreshold: u32,
		ProcessHeapFlags: u32,
		ProcessAffinityMask: u32,
		CSDVersion: u16,
		DependentLoadFlags: u16,
		EditList: u32,
		SecurityCookie: u32,
		SEHandlerTable: u32,
		SEHandlerCount: u32,
		GuardCFCheckFunctionPointer: u32,
		GuardCFDispatchFunctionPointer: u32,
		GuardCFFunctionTable: u32,
		GuardCFFunctionCount: u32,
		GuardFlags: u32,
		CodeIntegrity: IMAGE_LOAD_CONFIG_CODE_INTEGRITY,
		GuardAddressTakenIatEntryTable: u32,
		GuardAddressTakenIatEntryCount: u32,
		GuardLongJumpTargetTable: u32,
		GuardLongJumpTargetCount: u32,
		DynamicValueRelocTable: u32,
		CHPEMetadataPointer: u32,
		GuardRFFailureRoutine: u32,
		GuardRFFailureRoutineFunctionPointer: u32,
		DynamicValueRelocTableOffset: u32,
		DynamicValueRelocTableSection: u16,
		Reserved2: u16,
		GuardRFVerifyStackPointerFunctionPointer: u32,
		HotPatchTableOffset: u32,
		Reserved3: u32,
		EnclaveConfigurationPointer: u32,
		VolatileMetadataPointer: u32,
		GuardEHContinuationTable: u32,
		GuardEHContinuationCount: u32,
		GuardXFGCheckFunctionPointer: u32,
		GuardXFGDispatchFunctionPointer: u32,
		GuardXFGTableDispatchFunctionPointer: u32,
		CastGuardOsDeterminedFailureMode: u32,
		GuardMemcpyFunctionPointer: u32,
		UmaFunctionPointers: u32,
	}
}

load_config_directory! {
	IMAGE_LOAD_CONFIG_DIRECTORY64, LoadConfigOffsets64 {
		Size: u32,
		TimeDateStamp: u32,
		Version: IMAGE_VERSION<u16>,
		GlobalFlagsClear: u32,
		GlobalFlagsSet: u32,
		CriticalSectionDefaultTimeout: u32,
		DeCommitFreeBlockThreshold: U64,
		DeCommitTotalFreeThreshold: U64,
		LockPrefixTable: U64,
		MaximumAllocationSize: U64,
		VirtualMemoryThreshold: U64,
		ProcessAffinityMask: U64,
		ProcessHeapFlags: u32,
		CSDVersion: u16,
		DependentLoadFlags: u16,
		EditList: U64,
		SecurityCookie: U64,
		SEHandlerTable: U64,
		SEHandlerCount: U64,
		GuardCFCheckFunctionPointer: U64,
		GuardCFDispatchFunctionPointer: U64,
		GuardCFFunctionTable: U64,
		GuardCFFunctionCount: U64,
		GuardFlags: u32,
		CodeIntegrity: IMAGE_LOAD_CONFIG_CODE_INTEGRITY,
		GuardAddressTakenIatEntryTable: U64,
		GuardAddressTakenIatEntryCount: U64,
		GuardLongJumpTargetTable: U64,
		GuardLongJumpTargetCount: U64,
		DynamicValueRelocTable: U64,
		CHPEMetadataPointer: U64,
		GuardRFFailureRoutine: U64,
		GuardRFFailureRoutineFunctionPointer: U64,
		DynamicValueRelocTableOffset: u32,
		DynamicValueRelocTableSection: u16,
		Reserved2: u16,
		GuardRFVerifyStackPointerFunctionPointer: U64,
		HotPatchTableOffset: u32,
		Reserved3: u32,
		EnclaveConfigurationPointer: U64,
		VolatileMetadataPointer: U64,
		GuardEHContinuationTable: U64,
		GuardEHContinuationCount: U64,
		GuardXFGCheckFunctionPointer: U64,
		GuardXFGDispatchFunctionPointer: U64,
		GuardXFGTableDispatchFunctionPointer: U64,
		CastGuardOsDeterminedFailureMode: U64,
		GuardMemcpyFunctionPointer: U64,
		UmaFunctionPointers: U64,
	}
}

//----------------------------------------------------------------
// Control flow guard bits of the LoadConfig
//
// Note that IMAGE_GUARDCF is not an official name but to keep it separate from IMAGE_LOAD_CONFIG.
//
// References:
// https://docs.microsoft.com/en-us/windows/desktop/api/winnt/ns-winnt-_image_load_config_directory32
// https://docs.microsoft.com/en-us/windows/desktop/api/winnt/ns-winnt-_image_load_config_directory64
// https://redplait.blogspot.com/2016/10/imageloadconfigdirectory-from-sdk-14951.html
// https://lucasg.github.io/2017/02/05/Control-Flow-Guard/

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_LOAD_CONFIG_CODE_INTEGRITY {
	pub Flags: u16,
	pub Catalog: u16,
	pub CatalogOffset: u32,
	pub Reserved: u32,
}

pub const IMAGE_DYNAMIC_RELOCATION_GUARD_RF_PROLOGUE: u32 = 0x00000001;
pub const IMAGE_DYNAMIC_RELOCATION_GUARD_RF_EPILOGUE: u32 = 0x00000002;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_DYNAMIC_RELOCATION_TABLE {
	pub Version: u32,
	pub Size: u32,
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_DYNAMIC_RELOCATION32 {
	pub Symbol: u32,
	pub BaseRelocSize: u32,
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_DYNAMIC_RELOCATION64 {
	pub Symbol: U64,
	pub BaseRelocSize: u32,
}

pub const IMAGE_GUARD_CF_INSTRUMENTED: u32                    = 0x00000100;
pub const IMAGE_GUARD_CFW_INSTRUMENTED: u32                   = 0x00000200;
pub const IMAGE_GUARD_CF_FUNCTION_TABLE_PRESENT: u32          = 0x00000400;
pub const IMAGE_GUARD_SECURITY_COOKIE_UNUSED: u32             = 0x00000800;
pub const IMAGE_GUARD_PROTECT_DELAYLOAD_IAT: u32              = 0x00001000;
pub const IMAGE_GUARD_DELAYLOAD_IAT_IN_ITS_OWN_SECTION: u32   = 0x00002000;
pub const IMAGE_GUARD_CF_EXPORT_SUPPRESSION_INFO_PRESENT: u32 = 0x00004000;
pub const IMAGE_GUARD_CF_ENABLE_EXPORT_SUPPRESSION: u32       = 0x00008000;
pub const IMAGE_GUARD_CF_LONGJUMP_TABLE_PRESENT: u32          = 0x00010000;
pub const IMAGE_GUARD_RF_INSTRUMENTED: u32                    = 0x00020000;
pub const IMAGE_GUARD_RF_ENABLE: u32                          = 0x00040000;
pub const IMAGE_GUARD_RF_STRICT: u32                          = 0x00080000;
pub const IMAGE_GUARD_RETPOLINE_PRESENT: u32                  = 0x00100000;
pub const IMAGE_GUARD_EH_CONTINUATION_TABLE_PRESENT: u32      = 0x00400000;
pub const IMAGE_GUARD_XFG_ENABLED: u32                        = 0x00800000;
pub const IMAGE_GUARD_CASTGUARD_PRESENT: u32                  = 0x01000000;
pub const IMAGE_GUARD_MEMCPY_PRESENT: u32                     = 0x02000000;
pub const IMAGE_GUARD_CF_FUNCTION_TABLE_SIZE_MASK: u32        = 0xF0000000;
pub const IMAGE_GUARD_CF_FUNCTION_TABLE_SIZE_SHIFT: u32       = 28;

pub const IMAGE_GUARD_FLAG_FID_SUPPRESSED: u8         = 0x01;
pub const IMAGE_GUARD_FLAG_EXPORT_SUPPRESSED: u8      = 0x02;
pub const IMAGE_GUARD_FLAG_FID_LANGEXCPTHANDLER: u8   = 0x04;
pub const IMAGE_GUARD_FLAG_FID_XFG: u8                = 0x08;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_GUARDCF32 {
	pub GuardCFCheckFunctionPointer: u32,
	pub GuardCFDispatchFunctionPointer: u32,
	pub GuardCFFunctionTable: u32,
	pub GuardCFFunctionCount: u32,
	pub GuardFlags: u32,
	pub CodeIntegrity: IMAGE_LOAD_CONFIG_CODE_INTEGRITY,
	pub GuardAddressTakenIatEntryTable: u32,
	pub GuardAddressTakenIatEntryCount: u32,
	pub GuardLongJumpTargetTable: u32,
	pub GuardLongJumpTargetCount: u32,
	pub DynamicValueRelocTable: u32,
	pub CHPEMetadataPointer: u32,
	pub GuardRFFailureRoutine: u32,
	pub GuardRFFailureRoutineFunctionPointer: u32,
	pub DynamicValueRelocTableOffset: u32,
	pub DynamicValueRelocTableSection: u16,
	pub Reserved2: u16,
	pub GuardRFVerifyStackPointerFunctionPointer: u32,
	pub HotPatchTableOffset: u32,
	pub Reserved3: u32,
	pub EnclaveConfigurationPointer: u32,
	pub VolatileMetadataPointer: u32,
	pub GuardEHContinuationTable: u32,
	pub GuardEHContinuationCount: u32,
	pub GuardXFGCheckFunctionPointer: u32,
	pub GuardXFGDispatchFunctionPointer: u32,
	pub GuardXFGTableDispatchFunctionPointer: u32,
	pub CastGuardOsDeterminedFailureMode: u32,
	pub GuardMemcpyFunctionPointer: u32,
	pub UmaFunctionPointers: u32,
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_GUARDCF64 {
	pub GuardCFCheckFunctionPointer: U64,
	pub GuardCFDispatchFunctionPointer: U64,
	pub GuardCFFunctionTable: U64,
	pub GuardCFFunctionCount: U64,
	pub GuardFlags: u32,
	pub CodeIntegrity: IMAGE_LOAD_CONFIG_CODE_INTEGRITY,
	pub GuardAddressTakenIatEntryTable: U64,
	pub GuardAddressTakenIatEntryCount: U64,
	pub GuardLongJumpTargetTable: U64,
	pub GuardLongJumpTargetCount: U64,
	pub DynamicValueRelocTable: U64,
	pub CHPEMetadataPointer: U64,
	pub GuardRFFailureRoutine: U64,
	pub GuardRFFailureRoutineFunctionPointer: U64,
	pub DynamicValueRelocTableOffset: u32,
	pub DynamicValueRelocTableSection: u16,
	pub Reserved2: u16,
	pub GuardRFVerifyStackPointerFunctionPointer: U64,
	pub HotPatchTableOffset: u32,
	pub Reserved3: u32,
	pub EnclaveConfigurationPointer: U64,
	pub VolatileMetadataPointer: U64,
	pub GuardEHContinuationTable: U64,
	pub GuardEHContinuationCount: U64,
	pub GuardXFGCheckFunctionPointer: U64,
	pub GuardXFGDispatchFunctionPointer: U64,
	pub GuardXFGTableDispatchFunctionPointer: U64,
	pub CastGuardOsDeterminedFailureMode: U64,
	pub GuardMemcpyFunctionPointer: U64,
	pub UmaFunctionPointers: U64,
}

//----------------------------------------------------------------

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_TLS_DIRECTORY32 {
	pub StartAddressOfRawData: u32,
	pub EndAddressOfRawData: u32,
	pub AddressOfIndex: u32,
	pub AddressOfCallBacks: u32,
	pub SizeOfZeroFill: u32,
	pub Characteristics: u32,
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_TLS_DIRECTORY64 {
	pub StartAddressOfRawData: u64,
	pub EndAddressOfRawData: u64,
	pub AddressOfIndex: u64,
	pub AddressOfCallBacks: u64,
	pub SizeOfZeroFill: u32,
	pub Characteristics: u32,
}

//----------------------------------------------------------------

pub const WIN_CERT_REVISION_1_0: u16 = 0x0100;

pub const WIN_CERT_TYPE_X509: u16             = 0x0001;
pub const WIN_CERT_TYPE_PKCS_SIGNED_DATA: u16 = 0x0002;
pub const WIN_CERT_TYPE_RESERVED_1: u16       = 0x0003;
pub const WIN_CERT_TYPE_PKCS1_SIGN: u16       = 0x0009;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct WIN_CERTIFICATE {
	pub dwLength: u32,
	pub wRevision: u16,
	pub wCertificateType: u16,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub bCertificate: [u8; 0],
}

//----------------------------------------------------------------
// References
// https://docs.microsoft.com/en-gb/cpp/build/unwind-data-definitions-in-c
// https://www.reactos.org/wiki/Techwiki:SEH64
// http://www.osronline.com/article.cfm?article=469

pub const UWOP_PUSH_NONVOL: u8     = 0;  // info == register number
pub const UWOP_ALLOC_LARGE: u8     = 1;  // no info, alloc size in next 2 slots
pub const UWOP_ALLOC_SMALL: u8     = 2;  // info == size of allocation / 8 - 1
pub const UWOP_SET_FPREG: u8       = 3;  // no info, FP = RSP + UNWIND_INFO.FPRegOffset*16
pub const UWOP_SAVE_NONVOL: u8     = 4;  // info == register number, offset in next slot
pub const UWOP_SAVE_NONVOL_FAR: u8 = 5;  // info == register number, offset in next 2 slots
pub const UWOP_SAVE_XMM128: u8     = 8;  // info == XMM reg number, offset in next slot
pub const UWOP_SAVE_XMM128_FAR: u8 = 9;  // info == XMM reg number, offset in next 2 slots
pub const UWOP_PUSH_MACHFRAME: u8  = 10; // info == 0: no error-code, 1: error-code

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct UNWIND_CODE {
	pub CodeOffset: u8,
	pub UnwindOpInfo: u8,
}

pub const UNW_FLAG_NHANDLER: u8  = 0x00;
pub const UNW_FLAG_EHANDLER: u8  = 0x01;
pub const UNW_FLAG_UHANDLER: u8  = 0x02;
pub const UNW_FLAG_FHANDLER: u8  = 0x03; // inofficial
pub const UNW_FLAG_CHAININFO: u8 = 0x04;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct UNWIND_INFO {
	pub VersionFlags: u8,
	pub SizeOfProlog: u8,
	pub CountOfCodes: u8,
	pub FrameRegisterOffset: u8,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub UnwindCode: [UNWIND_CODE; 0],
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct RUNTIME_FUNCTION {
	pub BeginAddress: u32,
	pub EndAddress: u32,
	pub UnwindData: u32,
}

/// Low bit of `UnwindData` indicating an RVA to another `RUNTIME_FUNCTION`.
pub const RUNTIME_FUNCTION_INDIRECT: u32 = 0x1;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_ARM64_RUNTIME_FUNCTION_ENTRY {
	pub BeginAddress: u32,
	pub UnwindData: u32,
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct SCOPE_RECORD {
	pub BeginAddress: u32,
	pub EndAddress: u32,
	pub HandlerAddress: u32,
	pub JumpTarget: u32,
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct SCOPE_TABLE {
	pub Count: u32,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub ScopeRecord: [SCOPE_RECORD; 0],
}

//----------------------------------------------------------------
// http://www.debuginfo.com/articles/debuginfomatch.html
// https://docs.microsoft.com/en-us/windows/desktop/debug/pe-format#the-debug-section

#[derive(Copy, Clone, PartialEq, Eq)]
#[repr(C)]
pub struct GUID {
	pub Data1: u32,
	pub Data2: u16,
	pub Data3: u16,
	pub Data4: [u8; 8],
}

pub const IMAGE_DEBUG_TYPE_UNKNOWN: u32       = 0;
pub const IMAGE_DEBUG_TYPE_COFF: u32          = 1;
pub const IMAGE_DEBUG_TYPE_CODEVIEW: u32      = 2;
pub const IMAGE_DEBUG_TYPE_FPO: u32           = 3;
pub const IMAGE_DEBUG_TYPE_MISC: u32          = 4;
pub const IMAGE_DEBUG_TYPE_EXCEPTION: u32     = 5;
pub const IMAGE_DEBUG_TYPE_FIXUP: u32         = 6;
pub const IMAGE_DEBUG_TYPE_OMAP_TO_SRC: u32   = 7;
pub const IMAGE_DEBUG_TYPE_OMAP_FROM_SRC: u32 = 8;
pub const IMAGE_DEBUG_TYPE_BORLAND: u32       = 9;
pub const IMAGE_DEBUG_TYPE_RESERVED10: u32    = 10;
pub const IMAGE_DEBUG_TYPE_CLSID: u32         = 11;
pub const IMAGE_DEBUG_TYPE_VC_FEATURE: u32    = 12;
pub const IMAGE_DEBUG_TYPE_POGO: u32          = 13;
pub const IMAGE_DEBUG_TYPE_ILTCG: u32         = 14;
pub const IMAGE_DEBUG_TYPE_MPX: u32           = 15;
pub const IMAGE_DEBUG_TYPE_REPRO: u32         = 16;
pub const IMAGE_DEBUG_TYPE_EMBEDDED_PORTABLE_PDB: u32 = 17;
pub const IMAGE_DEBUG_TYPE_PDB_CHECKSUM: u32   = 19;
pub const IMAGE_DEBUG_TYPE_EX_DLLCHARACTERISTICS: u32 = 20;

pub const IMAGE_DLLCHARACTERISTICS_EX_CET_COMPAT: u32 = 0x01;
pub const IMAGE_DLLCHARACTERISTICS_EX_CET_COMPAT_STRICT_MODE: u32 = 0x02;
pub const IMAGE_DLLCHARACTERISTICS_EX_CET_SET_CONTEXT_IP_VALIDATION_RELAXED_MODE: u32 = 0x04;
pub const IMAGE_DLLCHARACTERISTICS_EX_CET_DYNAMIC_APIS_ALLOW_IN_PROC: u32 = 0x08;
pub const IMAGE_DLLCHARACTERISTICS_EX_CET_RESERVED_1: u32 = 0x10;
pub const IMAGE_DLLCHARACTERISTICS_EX_CET_RESERVED_2: u32 = 0x20;
pub const IMAGE_DLLCHARACTERISTICS_EX_FORWARD_CFI_COMPAT: u32 = 0x40;
pub const IMAGE_DLLCHARACTERISTICS_EX_HOTPATCH_COMPATIBLE: u32 = 0x80;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_DEBUG_DIRECTORY {
	pub Characteristics: u32,
	pub TimeDateStamp: u32,
	pub Version: IMAGE_VERSION<u16>,
	pub Type: u32,
	pub SizeOfData: u32,
	pub AddressOfRawData: u32,
	pub PointerToRawData: u32,
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_DEBUG_CV_INFO_PDB20 {
	pub CvSignature: u32,
	pub Offset: u32,
	pub TimeDateStamp: u32,
	pub Age: u32,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub PdbFileName: [u8; 0],
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_DEBUG_CV_INFO_PDB70 {
	pub CvSignature: u32,
	pub Signature: GUID,
	pub Age: u32,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub PdbFileName: [u8; 0],
}

pub const IMAGE_DEBUG_MISC_EXENAME: u32 = 1;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_DEBUG_MISC {
	pub DataType: u32,
	pub Length: u32,
	pub Unicode: u8,
	#[cfg_attr(feature = "serde", serde(skip))]
	pub Reserved: [u8; 3],
	#[cfg_attr(feature = "serde", serde(skip))]
	pub Name: [u8; 0],
}

pub const FRAME_FPO: u16 = 0;
pub const FRAME_TRAP: u16 = 1;
pub const FRAME_TSS: u16 = 2;
pub const FRAME_NONFPO: u16 = 3;

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct FPO_DATA {
	// offset 1st byte of function code
	pub ulOffStart: u32,
	// # bytes in function
	pub cbProcSize: u32,
	// # bytes in locals/4
	pub cdwLocals: u32,
	// # bytes in params/4
	pub cdwParams: u16,
	// # bytes in prolog
	pub cbProlog: u8,
	// cbRegs   : 3  // # regs saved
	// fHasSEH  : 1  // TRUE if SEH in func
	// fUseBP   : 1  // TRUE if EBP has been allocated
	// reserved : 1  // reserved for future use
	// cbFrame  : 2  // frame type
	pub fFlags: u8,
}
impl FPO_DATA {
	/// Number of registers saved in the prolog.
	pub fn saved_registers(&self) -> u8 {
		self.fFlags & 7
	}
	/// Whether the function uses structured exception handling.
	pub fn has_seh(&self) -> bool {
		self.fFlags & 8 != 0
	}
	/// Whether the function allocates EBP.
	pub fn uses_ebp(&self) -> bool {
		self.fFlags & 16 != 0
	}
	/// Frame type as one of the `FRAME_*` constants.
	pub fn frame_type(&self) -> u16 {
		u16::from(self.fFlags >> 6)
	}
}

#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[repr(C)]
pub struct IMAGE_DEBUG_VC_FEATURE {
	pub PreVCPP: u32, // Pre-VC++ 11.00
	pub CCPP: u32,    // C/C++
	pub GS: u32,      // /GS
	pub SDL: u32,     // /sdl
	pub GuardN: u32,  // guardN
}

//----------------------------------------------------------------

unsafe impl Pod for IMAGE_DOS_HEADER {}
unsafe impl Pod for IMAGE_FILE_HEADER {}
unsafe impl Pod for IMAGE_DATA_DIRECTORY {}
unsafe impl Pod for IMAGE_COR20_HEADER {}
unsafe impl Pod for CLR_METADATA_ROOT {}
unsafe impl Pod for CLR_METADATA_STORAGE_HEADER {}
unsafe impl Pod for CLR_METADATA_STREAM_HEADER {}
unsafe impl Pod for CLR_METADATA_TABLES_HEADER {}
unsafe impl<T: Pod> Pod for IMAGE_VERSION<T> {}
unsafe impl Pod for IMAGE_OPTIONAL_HEADER32 {}
unsafe impl Pod for IMAGE_OPTIONAL_HEADER64 {}
unsafe impl Pod for IMAGE_NT_HEADERS32 {}
unsafe impl Pod for IMAGE_NT_HEADERS64 {}
unsafe impl Pod for IMAGE_SECTION_HEADER {}
unsafe impl Pod for IMAGE_EXPORT_DIRECTORY {}
unsafe impl Pod for IMAGE_IMPORT_DESCRIPTOR {}
unsafe impl Pod for IMAGE_RESOURCE_DIRECTORY {}
unsafe impl Pod for IMAGE_RESOURCE_DIRECTORY_ENTRY {}
unsafe impl Pod for IMAGE_RESOURCE_DATA_ENTRY {}
unsafe impl Pod for VS_VERSION {}
unsafe impl Pod for VS_FIXEDFILEINFO {}
unsafe impl Pod for IMAGE_BASE_RELOCATION {}
unsafe impl Pod for U16 {}
unsafe impl Pod for U32 {}
unsafe impl Pod for U64 {}
unsafe impl Pod for IMAGE_LOAD_CONFIG_DIRECTORY32 {}
unsafe impl Pod for IMAGE_LOAD_CONFIG_DIRECTORY64 {}
unsafe impl Pod for IMAGE_LOAD_CONFIG_CODE_INTEGRITY {}
unsafe impl Pod for IMAGE_DYNAMIC_RELOCATION_TABLE {}
unsafe impl Pod for IMAGE_DYNAMIC_RELOCATION32 {}
unsafe impl Pod for IMAGE_DYNAMIC_RELOCATION64 {}
unsafe impl Pod for IMAGE_GUARDCF32 {}
unsafe impl Pod for IMAGE_GUARDCF64 {}
unsafe impl Pod for IMAGE_TLS_DIRECTORY32 {}
unsafe impl Pod for IMAGE_TLS_DIRECTORY64 {}
unsafe impl Pod for WIN_CERTIFICATE {}
unsafe impl Pod for UNWIND_CODE {}
unsafe impl Pod for UNWIND_INFO {}
unsafe impl Pod for RUNTIME_FUNCTION {}
unsafe impl Pod for IMAGE_ARM64_RUNTIME_FUNCTION_ENTRY {}
unsafe impl Pod for SCOPE_RECORD {}
unsafe impl Pod for SCOPE_TABLE {}
unsafe impl Pod for GUID {}
unsafe impl Pod for IMAGE_DEBUG_DIRECTORY {}
unsafe impl Pod for IMAGE_DEBUG_CV_INFO_PDB20 {}
unsafe impl Pod for IMAGE_DEBUG_CV_INFO_PDB70 {}
unsafe impl Pod for IMAGE_DEBUG_MISC {}
unsafe impl Pod for FPO_DATA {}
unsafe impl Pod for IMAGE_DEBUG_VC_FEATURE {}

//----------------------------------------------------------------

assert_sizeof!(64, IMAGE_DOS_HEADER);
assert_sizeof!(20, IMAGE_FILE_HEADER);
assert_sizeof!(8, IMAGE_DATA_DIRECTORY);
assert_sizeof!(72, IMAGE_COR20_HEADER);
assert_sizeof!(16, CLR_METADATA_ROOT);
assert_sizeof!(4, CLR_METADATA_STORAGE_HEADER);
assert_sizeof!(8, CLR_METADATA_STREAM_HEADER);
assert_sizeof!(24, CLR_METADATA_TABLES_HEADER);
assert_alignof!(4, CLR_METADATA_ROOT);
assert_alignof!(4, CLR_METADATA_STREAM_HEADER);
assert_alignof!(4, CLR_METADATA_TABLES_HEADER);
assert_offsetof!(8, CLR_METADATA_TABLES_HEADER, Valid);
assert_offsetof!(16, CLR_METADATA_TABLES_HEADER, Sorted);
assert_alignof!(4, IMAGE_COR20_HEADER);
assert_offsetof!(20, IMAGE_COR20_HEADER, EntryPointToken);
assert_offsetof!(64, IMAGE_COR20_HEADER, ManagedNativeHeader);
assert_sizeof!(96, IMAGE_OPTIONAL_HEADER32); // Unsized
assert_sizeof!(112, IMAGE_OPTIONAL_HEADER64); // Unsized
assert_alignof!(4, IMAGE_OPTIONAL_HEADER64);
assert_offsetof!(24, IMAGE_OPTIONAL_HEADER64, ImageBase);
assert_offsetof!(72, IMAGE_OPTIONAL_HEADER64, SizeOfStackReserve);
assert_offsetof!(108, IMAGE_OPTIONAL_HEADER64, NumberOfRvaAndSizes);
assert_sizeof!(120, IMAGE_NT_HEADERS32); // Unsized
assert_sizeof!(136, IMAGE_NT_HEADERS64); // Unsized
assert_alignof!(4, IMAGE_NT_HEADERS64);
assert_sizeof!(40, IMAGE_SECTION_HEADER);
assert_sizeof!(40, IMAGE_EXPORT_DIRECTORY);
assert_sizeof!(20, IMAGE_IMPORT_DESCRIPTOR);
assert_alignof!(1, IMAGE_IMPORT_DESCRIPTOR);
assert_sizeof!(16, IMAGE_RESOURCE_DIRECTORY);
assert_sizeof!(8, IMAGE_RESOURCE_DIRECTORY_ENTRY);
assert_sizeof!(16, IMAGE_RESOURCE_DATA_ENTRY);
assert_sizeof!(8, IMAGE_BASE_RELOCATION);
assert_sizeof!(2, U16);
assert_alignof!(1, U16);
assert_sizeof!(4, U32);
assert_alignof!(1, U32);
assert_sizeof!(8, U64);
assert_alignof!(1, U64);
assert_sizeof!(196, IMAGE_LOAD_CONFIG_DIRECTORY32);
assert_offsetof!(44, IMAGE_LOAD_CONFIG_DIRECTORY32, ProcessHeapFlags);
assert_offsetof!(48, IMAGE_LOAD_CONFIG_DIRECTORY32, ProcessAffinityMask);
assert_sizeof!(328, IMAGE_LOAD_CONFIG_DIRECTORY64);
assert_alignof!(4, IMAGE_LOAD_CONFIG_DIRECTORY64);
assert_offsetof!(24, IMAGE_LOAD_CONFIG_DIRECTORY64, DeCommitFreeBlockThreshold);
assert_offsetof!(64, IMAGE_LOAD_CONFIG_DIRECTORY64, ProcessAffinityMask);
assert_offsetof!(72, IMAGE_LOAD_CONFIG_DIRECTORY64, ProcessHeapFlags);
assert_offsetof!(144, IMAGE_LOAD_CONFIG_DIRECTORY64, GuardFlags);
assert_offsetof!(320, IMAGE_LOAD_CONFIG_DIRECTORY64, UmaFunctionPointers);
assert_sizeof!(3 * 4, IMAGE_LOAD_CONFIG_CODE_INTEGRITY);
assert_sizeof!(2 * 4, IMAGE_DYNAMIC_RELOCATION_TABLE); // Unsized
assert_sizeof!(2 * 4, IMAGE_DYNAMIC_RELOCATION32); // Unsized
assert_sizeof!(3 * 4, IMAGE_DYNAMIC_RELOCATION64); // Unsized
assert_sizeof!(31 * 4, IMAGE_GUARDCF32);
assert_offsetof!(120, IMAGE_GUARDCF32, UmaFunctionPointers);
assert_sizeof!(54 * 4, IMAGE_GUARDCF64);
assert_alignof!(4, IMAGE_GUARDCF64);
assert_offsetof!(208, IMAGE_GUARDCF64, UmaFunctionPointers);
assert_sizeof!(24, IMAGE_TLS_DIRECTORY32);
assert_sizeof!(40, IMAGE_TLS_DIRECTORY64);
assert_sizeof!(2, UNWIND_CODE);
assert_sizeof!(4, UNWIND_INFO); // Unsized
assert_sizeof!(12, RUNTIME_FUNCTION);
assert_sizeof!(8, IMAGE_ARM64_RUNTIME_FUNCTION_ENTRY);
assert_sizeof!(4, SCOPE_TABLE); // Unsized
assert_sizeof!(16, SCOPE_RECORD);
assert_sizeof!(16, GUID);
assert_sizeof!(28, IMAGE_DEBUG_DIRECTORY);
assert_sizeof!(16, IMAGE_DEBUG_CV_INFO_PDB20); // Unsized
assert_sizeof!(24, IMAGE_DEBUG_CV_INFO_PDB70); // Unsized
assert_sizeof!(12, IMAGE_DEBUG_MISC); // Unsized
assert_sizeof!(20, IMAGE_DEBUG_VC_FEATURE);
