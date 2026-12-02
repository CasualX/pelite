// SPDX-License-Identifier: GPL-3.0-only

const textDecoder = new TextDecoder("utf-8");
const textEncoder = new TextEncoder();
const tlvTextDecoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

// Keep in sync with rust/src/tlv.rs. Only strings and byte buffers carry
// a byte length. Arrays and objects end with an End tag.
const TlvTag = {
	False: 0, True: 1,
	U8: 2, U16: 3, U32: 4, U64: 5, U128: 6,
	I8: 7, I16: 8, I32: 9, I64: 10, I128: 11,
	F32: 12, F64: 13, StringU8len: 14, StringU32len: 15, Null: 16,
	BytesU8len: 17, BytesU32len: 18, Array: 19, Object: 20, End: 255,
};

/** @param {Uint8Array} bytes @returns {*} */
function decodeTlv(bytes) {
	let view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
	let offset = 0;

	/** @param {number} width */
	function advance(width) {
		let start = offset;
		offset += width;
		return start;
	}

	/** @param {number} length */
	function readBlob(length) {
		let start = advance(length);
		if (offset > bytes.length) throw new Error("Truncated TLV byte payload");
		return bytes.subarray(start, offset);
	}

	function readU128() {
		let low = view.getBigUint64(advance(8), true);
		let high = view.getBigUint64(advance(8), true);
		return (high << 64n) | low;
	}

	/** @param {number} [tag] @returns {*} */
	function readValue(tag = view.getUint8(offset++)) {
		switch (tag) {
			case TlvTag.False: return false;
			case TlvTag.True: return true;
			case TlvTag.U8: return view.getUint8(offset++);
			case TlvTag.U16: return view.getUint16(advance(2), true);
			case TlvTag.U32: return view.getUint32(advance(4), true);
			case TlvTag.U64: return view.getBigUint64(advance(8), true);
			case TlvTag.U128: return readU128();
			case TlvTag.I8: return view.getInt8(offset++);
			case TlvTag.I16: return view.getInt16(advance(2), true);
			case TlvTag.I32: return view.getInt32(advance(4), true);
			case TlvTag.I64: return view.getBigInt64(advance(8), true);
			case TlvTag.I128: return BigInt.asIntN(128, readU128());
			case TlvTag.F32: return view.getFloat32(advance(4), true);
			case TlvTag.F64: return view.getFloat64(advance(8), true);
			case TlvTag.StringU8len: return tlvTextDecoder.decode(readBlob(view.getUint8(offset++)));
			case TlvTag.StringU32len: return tlvTextDecoder.decode(readBlob(view.getUint32(advance(4), true)));
			case TlvTag.Null: return null;
			case TlvTag.BytesU8len: return readBlob(view.getUint8(offset++)).slice();
			case TlvTag.BytesU32len: return readBlob(view.getUint32(advance(4), true)).slice();
			case TlvTag.Array: {
				let array = [];
				for (let next; (next = view.getUint8(offset++)) !== TlvTag.End;) {
					array.push(readValue(next));
				}
				return array;
			}
			case TlvTag.Object: {
				/** @type {Record<string, *>} */
				let object = {};
				for (let next; (next = view.getUint8(offset++)) !== TlvTag.End;) {
					let key = String(readValue(next));
					let value = readValue();
					if (key === "__proto__") {
						Object.defineProperty(object, key, { value, writable: true, enumerable: true, configurable: true });
					}
					else {
						object[key] = value;
					}
				}
				return object;
			}
			default: throw new Error(`Unexpected TLV tag ${tag}`);
		}
	}

	let value = readValue();
	if (offset !== bytes.length) throw new Error("Trailing bytes after TLV value");
	return value;
}

/** @type {*} */
let result = null;
let imports = {
	env: {
		// Decode while the Rust output buffer is live.
		/** @param {number} ptr @param {number} len */
		returnTlv(ptr, len) {
			try {
				result = decodeTlv(new Uint8Array(instance.exports.memory.buffer, ptr >>> 0, len >>> 0));
			}
			catch (error) {
				result = error;
			}
		},
		// Returns an UTF-8 string
		/** @param {number} ptr @param {number} len */
		returnString(ptr, len) {
			result = textDecoder.decode(new Uint8Array(instance.exports.memory.buffer, ptr, len));
		},
		// Returns an error
		/** @param {number} ptr @param {number} len */
		returnError(ptr, len) {
			let message = textDecoder.decode(new Uint8Array(instance.exports.memory.buffer, ptr, len));
			result = new Error(message);
		},
		// Returns a copied byte array
		/** @param {number} ptr @param {number} len */
		returnUint8Array(ptr, len) {
			result = new Uint8Array(instance.exports.memory.buffer, ptr, len).slice();
		},
		// Returns a byte array borrowing the WebAssembly memory
		/** @param {number} ptr @param {number} len */
		returnUint8Slice(ptr, len) {
			result = new Uint8Array(instance.exports.memory.buffer, ptr, len);
		},
		returnNull() {
			result = null;
		},
		// Debugging and logging
		/** @param {number} ptr @param {number} len */
		consoleLog(ptr, len) {
			let string = textDecoder.decode(new Uint8Array(instance.exports.memory.buffer, ptr, len));
			console.log(string);
		},
	},
};

/** @type {*} */
let instance;

/** @returns {*} The value supplied by the most recent WebAssembly call. */
function takeResult() {
	let value = result;
	result = null;
	return value;
}

class WasmBytes {
	/** @param {Uint8Array} bytes */
	constructor(bytes) {
		this.length = bytes.length;
		this.address = instance.exports.bytesAllocate(this.length);

		new Uint8Array(instance.exports.memory.buffer, this.address, this.length).set(bytes);
	}

	forget() {
		this.address = 0;
		this.length = 0;
	}

	[Symbol.dispose]() {
		if (this.address !== 0) {
			instance.exports.bytesFree(this.address, this.length);
			this.address = 0;
			this.length = 0;
		}
	}
}

class WasmString {
	/** @param {string} string */
	constructor(string) {
		let bytes = textEncoder.encode(string);

		this.length = bytes.length;
		this.address = instance.exports.bytesAllocate(this.length);

		new Uint8Array(instance.exports.memory.buffer, this.address, this.length).set(bytes);
	}

	[Symbol.dispose]() {
		if (this.address !== 0) {
			instance.exports.bytesFree(this.address, this.length);
			this.address = 0;
			this.length = 0;
		}
	}
}

const wasmURL = new URL("./pelite.wasm", import.meta.url);
const response = await fetch(wasmURL);
if (!response.ok) {
	throw new Error(`Unable to load ${wasmURL}: ${response.status} ${response.statusText}`);
}
({ instance } = await WebAssembly.instantiate(await response.arrayBuffer(), imports));

/**
 * Demangle an MSVC or Itanium C++ symbol. Return the original name if it cannot be demangled.
 * @param {string} name
 * @returns {string}
 */
export function demangle(name) {
	if (typeof name !== "string") {
		throw new TypeError("Expected a symbol name");
	}
	using input = new WasmString(name);
	instance.exports.demangleSymbol(input.address, input.length);
	return takeResult() ?? name;
}

/**
 * A value returned by the WebAssembly module, or an error reported by it.
 *
 * @template T
 * @typedef {T | Error} Result
 */

/** Complete #factmap text, including its header. @typedef {string} FactMapText */
/** One factmap record without a header or line ending. @typedef {string} FactRecordText */

/**
 * @typedef {object} DisassembledInstruction
 * @property {number} rva The instruction address relative to the image base, an unsigned 32-bit value.
 * @property {string} prefix The section name at the requested start.
 * @property {string | null} label The symbol name at the instruction start, or null if absent.
 * @property {number[]} bytes The encoded instruction bytes.
 * @property {string} instruction The formatted instruction.
 * @property {string[]} comments Annotations, including symbols inside the instruction; empty if none.
 */

/**
 * @typedef {object} DisasmOptions
 * @property {number} [lookback=0] Decode up to this many bytes earlier and include overlapping instructions.
 */

/**
 * @typedef {object} ScannerMatch
 * @property {number} rva The RVA at which the pattern matched.
 * @property {number[]} save The pattern's captured values.
 */

/**
 * @typedef {object} ScannerMatchOptions
 * @property {number} [limit=0] Maximum number of matches to return; zero means unlimited.
 */

/**
 * @typedef {object} ReadOptions
 * @property {boolean} [zerofill=false] Allow scalar/pointer reads from virtual section tails.
 * @property {number} [string_preview_length=256] Maximum bytes/code units in string previews.
 * @property {number} [max_dynamic_array_length=1024] Maximum element count for field-length arrays.
 */

/**
 * @typedef {{ $error: string, $rva: number | null }} ReadError
 */

/**
 * @typedef {number | bigint | string | null | ReadError | ReadValue[] | { [field: string]: ReadValue }} ReadValue
 */

/**
 * @typedef {object} PeFileHeader
 * @property {number} Machine
 * @property {number} NumberOfSections
 * @property {number} TimeDateStamp
 * @property {number} PointerToSymbolTable
 * @property {number} NumberOfSymbols
 * @property {number} SizeOfOptionalHeader
 * @property {number} Characteristics
 */

/**
 * @typedef {object} PeOptionalHeader
 * @property {number} Magic
 * @property {string} LinkerVersion
 * @property {number} SizeOfCode
 * @property {number} SizeOfInitializedData
 * @property {number} SizeOfUninitializedData
 * @property {number} AddressOfEntryPoint
 * @property {number} [BaseOfData] Present only in PE32.
 * @property {number} BaseOfCode
 * @property {number | bigint} ImageBase PE32+ uses bigint.
 * @property {number} SectionAlignment
 * @property {number} FileAlignment
 * @property {string} OperatingSystemVersion
 * @property {string} ImageVersion
 * @property {string} SubsystemVersion
 * @property {number} Win32VersionValue
 * @property {number} SizeOfImage
 * @property {number} SizeOfHeaders
 * @property {number} CheckSum
 * @property {number} Subsystem
 * @property {number} DllCharacteristics
 * @property {number | bigint} SizeOfStackReserve
 * @property {number | bigint} SizeOfStackCommit
 * @property {number | bigint} SizeOfHeapReserve
 * @property {number | bigint} SizeOfHeapCommit
 * @property {number} LoaderFlags
 * @property {number} NumberOfRvaAndSizes
 */

/** @typedef {{ Name: string | Uint8Array, VirtualAddress: number, VirtualSize: number, SizeOfRawData: number, PointerToRawData: number, Characteristics: number }} PeSectionHeader */
/** @typedef {{ VirtualAddress: number, Size: number }} PeDataDirectory */
/** @typedef {{ Signature: number, FileHeader: PeFileHeader, OptionalHeader: PeOptionalHeader }} PeNtHeaders */
/** @typedef {{ DosHeader: PeDosHeader, NtHeaders: PeNtHeaders, SectionHeaders: PeSectionHeader[], DataDirectory: PeDataDirectory[], details: Record<string, unknown> & { 'DataDirectory.Names': (string | null)[] } }} PeHeaders */

/** @typedef {{ ByName: { name: string, hint: number }, ByOrdinal?: never } | { ByOrdinal: { ord: number }, ByName?: never }} PeImportedSymbol */
/** @typedef {{ address: number, import: PeImportedSymbol | null }} PeImportEntry */
/** @typedef {{ OriginalFirstThunk: number, TimeDateStamp: number, ForwarderChain: number, Name: number, FirstThunk: number }} PeImportDescriptorImage */
/** @typedef {{ image: PeImportDescriptorImage, dll_name: string | null, imports: PeImportEntry[] | null }} PeImportDescriptor */

/** @typedef {{ image: Record<string, unknown>, dll_name: string | null, ordinal_base: number, functions: (number | null | string)[], names: Record<string, number> }} PeExportDirectory */
/** @typedef {{ product: number, build: number, count: number }} PeRichRecord */
/** @typedef {{ xor_key: number, checksum: number, records: PeRichRecord[] }} PeRichStructure */
/** @typedef {{ fixed: Record<string, number | string> | null, strings: Record<string, Record<string, string>>, langs: string[] }} PeVersionInfo */
/** @typedef {{ image: { OffsetToData: number, Size: number, CodePage: number, Reserved: number }, size: number, code_page: number, bytes: string | null }} PeResourceData */
/** @typedef {{ name: ResourceName | null, directory?: PeResourceTreeEntry[] | null, data?: PeResourceData | null }} PeResourceTreeEntry */

/**
 * @typedef {object} PeDosHeader
 * @property {number} e_magic
 * @property {number} e_cblp
 * @property {number} e_cp
 * @property {number} e_crlc
 * @property {number} e_cparhdr
 * @property {number} e_minalloc
 * @property {number} e_maxalloc
 * @property {number} e_ss
 * @property {number} e_sp
 * @property {number} e_csum
 * @property {number} e_ip
 * @property {number} e_cs
 * @property {number} e_lfarlc
 * @property {number} e_ovno
 * @property {number[]} e_res
 * @property {number} e_oemid
 * @property {number} e_oeminfo
 * @property {number[]} e_res2
 * @property {number} e_lfanew
 */

/** Relocation RVAs and types are parallel arrays. @typedef {{ rvas: number[], types: number[] }} PeBaseRelocations */
/** @typedef {{ Flags: number, Catalog: number, CatalogOffset: number, Reserved: number }} PeLoadConfigCodeIntegrity */

/**
 * @typedef {object} PeLoadConfigImage
 * @property {number} Size
 * @property {number} TimeDateStamp
 * @property {string} Version
 * @property {number} GlobalFlagsClear
 * @property {number} GlobalFlagsSet
 * @property {number} CriticalSectionDefaultTimeout
 * @property {number | bigint} DeCommitFreeBlockThreshold
 * @property {number | bigint} DeCommitTotalFreeThreshold
 * @property {number | bigint} LockPrefixTable
 * @property {number | bigint} MaximumAllocationSize
 * @property {number | bigint} VirtualMemoryThreshold
 * @property {number | bigint} ProcessAffinityMask
 * @property {number} ProcessHeapFlags
 * @property {number} CSDVersion
 * @property {number} DependentLoadFlags
 * @property {number | bigint} EditList
 * @property {number | bigint} SecurityCookie
 * @property {number | bigint} SEHandlerTable
 * @property {number | bigint} SEHandlerCount
 * @property {number | bigint} GuardCFCheckFunctionPointer
 * @property {number | bigint} GuardCFDispatchFunctionPointer
 * @property {number | bigint} GuardCFFunctionTable
 * @property {number | bigint} GuardCFFunctionCount
 * @property {number} GuardFlags
 * @property {PeLoadConfigCodeIntegrity} CodeIntegrity
 * @property {number | bigint} GuardAddressTakenIatEntryTable
 * @property {number | bigint} GuardAddressTakenIatEntryCount
 * @property {number | bigint} GuardLongJumpTargetTable
 * @property {number | bigint} GuardLongJumpTargetCount
 * @property {number | bigint} DynamicValueRelocTable
 * @property {number | bigint} CHPEMetadataPointer
 * @property {number | bigint} GuardRFFailureRoutine
 * @property {number | bigint} GuardRFFailureRoutineFunctionPointer
 * @property {number} DynamicValueRelocTableOffset
 * @property {number} DynamicValueRelocTableSection
 * @property {number} Reserved2
 * @property {number | bigint} GuardRFVerifyStackPointerFunctionPointer
 * @property {number} HotPatchTableOffset
 * @property {number} Reserved3
 * @property {number | bigint} EnclaveConfigurationPointer
 * @property {number | bigint} VolatileMetadataPointer
 * @property {number | bigint} GuardEHContinuationTable
 * @property {number | bigint} GuardEHContinuationCount
 * @property {number | bigint} GuardXFGCheckFunctionPointer
 * @property {number | bigint} GuardXFGDispatchFunctionPointer
 * @property {number | bigint} GuardXFGTableDispatchFunctionPointer
 * @property {number | bigint} CastGuardOsDeterminedFailureMode
 * @property {number | bigint} GuardMemcpyFunctionPointer
 * @property {number | bigint} UmaFunctionPointers
 */

/** Missing fields in older load-config revisions are zero-filled in image.
 * Offsets are byte offsets from the start of the load configuration directory.
 * @typedef {{ image: PeLoadConfigImage, offsets: Record<keyof PeLoadConfigImage, number>, size: number, security_cookie: number | bigint | null, se_handler_table: number[] | null }} PeLoadConfig
 */

/** @typedef {{ BeginAddress: number, EndAddress: number, UnwindData: number }} PeRuntimeFunctionImage */
/** @typedef {{ CodeOffset: number, UnwindOpInfo: number }} PeUnwindCode */
/** @typedef {{ version: number, flags: number, size_of_prolog: number, frame_register: number, frame_offset: number, unwind_codes: PeUnwindCode[] }} PeUnwindInfo */
/** @typedef {{ image: PeRuntimeFunctionImage, unwind_info: PeUnwindInfo | null }} PeRuntimeFunction */

/**
 * @typedef {object} PeDebugDirectoryImage
 * @property {number} Characteristics
 * @property {number} TimeDateStamp
 * @property {string} Version
 * @property {number} Type
 * @property {number} SizeOfData
 * @property {number} AddressOfRawData
 * @property {number} PointerToRawData
 */

/**
 * @typedef {object} PeCodeView20Image
 * @property {number} CvSignature
 * @property {number} Offset
 * @property {number} TimeDateStamp
 * @property {number} Age
 */

/**
 * @typedef {object} PeCodeView70Image
 * @property {number} CvSignature
 * @property {string} Signature
 * @property {number} Age
 */

/**
 * @typedef {object} PeDebugMiscImage
 * @property {number} DataType
 * @property {number} Length
 * @property {number} Unicode
 */

/** @typedef {{ format: 'NB10', image: PeCodeView20Image, pdb_file_name: string } | { format: 'RSDS', image: PeCodeView70Image, pdb_file_name: string }} PeCodeView */
/** @typedef {{ ulOffStart: number, cbProcSize: number, cdwLocals: number, cdwParams: number, cbProlog: number, fFlags: number }} PeFpoFunction */
/** @typedef {{ functions: PeFpoFunction[] }} PeFpo */
/** Unicode debug names retain their UTF-16 code units. @typedef {{ image: PeDebugMiscImage, name: string | number[] }} PeDebugMisc */
/** @typedef {{ data: number[] }} PeDebugReserved10 */
/** @typedef {{ PreVCPP: number, CCPP: number, GS: number, SDL: number, GuardN: number | null }} PeDebugVcFeature */
/** @typedef {{ rva: number, size: number, name: string }} PePgoSection */
/** These are serialized Rust results, not JavaScript Error instances.
 * @typedef {{ signature: string, sections: ({ Ok: PePgoSection, Err?: never } | { Err: string, Ok?: never })[] }} PePgo
 */
/** @typedef {Record<string, never>} PeIltcg */
/** The build hash is a lowercase hex string when present. @typedef {{ hash: string | null }} PeDebugRepro */
/** @typedef {{ uncompressed_size: number, compressed_size: number }} PeEmbeddedPortablePdb */
/** The checksum is a lowercase hex string. @typedef {{ algorithm: string, checksum: string }} PePdbChecksum */
/** @typedef {{ bits: number, flags: string[] }} PeExDllChars */
/** Unsupported entries have null content. Malformed supported entries contain a `$error` object.
 * @typedef {{ image: PeDebugDirectoryImage, type: string | null, entry: PeCodeView | PeFpo | PeDebugMisc | PeDebugReserved10 | PeDebugVcFeature | PePgo | PeIltcg | PeDebugRepro | PeEmbeddedPortablePdb | PePdbChecksum | PeExDllChars | { $error: string } | null }} PeDebugDirectoryEntry
 */

/** @typedef {{ dwLength: number, wRevision: number, wCertificateType: number }} PeCertificateImage */
/** The payload is base64-encoded. @typedef {{ image: PeCertificateImage, payload: string }} PeCertificate */
/** A malformed entry appears as a `$error` object after any valid certificates.
 * @typedef {(PeCertificate | { $error: string })[]} PeSecurityDirectory
 */

/** A resource name or unsigned 32-bit resource ID. @typedef {string | number} ResourceName */

/**
 * File MD5/SHA-256 and conventional import hash, encoded as lowercase hex.
 * A null imphash means imports could not be fully parsed. Absent imports hash the empty sequence.
 * @typedef {{ md5: string, sha256: string, imphash: string | null }} PeHashes
 */

/**
 * Parsed TLS directory. A null callback array can mean an absent pointer or unreadable data;
 * image.AddressOfCallBacks distinguishes the absent pointer (zero).
 * @typedef {{ image: Record<string, number | bigint> & { AddressOfCallBacks: number | bigint }, raw_data: string | null, callbacks: number[] | bigint[] | null }} PeTls
 */

/**
 * Shannon entropy (0–8 bits per byte) of a section's raw data and up to 16 evenly sized samples.
 * Empty or unreadable raw data has null entropy and an empty sample array.
 * @typedef {{ entropy: number | null, samples: number[] }} SectionEntropy
 */

/**
 * @param {ResourceName} name
 * @returns {string}
 */
function resourceName(name) {
	if (typeof name === "string") {
		return name;
	}
	if (Number.isInteger(name) && name >= 0 && name <= 0xffff_ffff) {
		return `#${name}`;
	}
	throw new TypeError("A resource name must be a string or an unsigned 32-bit integer");
}

/**
 * Read-only access to a PE image backed by WebAssembly memory.
 *
 * Parsing methods return an `Error` value when the image cannot satisfy a request.
 * Dispose the file when it is no longer needed.
 */
export class PeFile {
	/**
	 * Parses a PE file from a byte array.
	 *
	 * @param {Uint8Array} bytes The complete PE file.
	 */
	constructor(bytes) {
		if (!(bytes instanceof Uint8Array)) {
			throw new TypeError("PeFile expects a Uint8Array");
		}
		using wasmBytes = new WasmBytes(bytes);
		/** @private @type {number} */
		this.p = instance.exports.pefileNew(wasmBytes.address, wasmBytes.length);
		wasmBytes.forget();
		if (!this.p) {
			throw takeResult() ?? new Error("Unable to construct PeFile");
		}
		takeResult();
	}

	/** Releases the PE image from WebAssembly memory. */
	dispose() {
		if (this.p !== 0) {
			instance.exports.pefileDrop(this.p);
			this.p = 0;
		}
	}

	/** Releases the PE image when used with explicit resource management. */
	[Symbol.dispose]() {
		this.dispose();
	}

	/** @returns {Result<PeDosHeader>} Parsed DOS header. */
	dosHeader() {
		instance.exports.pefileDosHeader(this.p);
		return takeResult();
	}

	/** @returns {Result<PeNtHeaders>} Parsed NT headers. */
	ntHeaders() {
		instance.exports.pefileNtHeaders(this.p);
		return takeResult();
	}

	/** @returns {Result<PeFileHeader>} Parsed COFF file header. */
	fileHeader() {
		instance.exports.pefileFileHeader(this.p);
		return takeResult();
	}

	/** @returns {Result<PeOptionalHeader>} Parsed optional header. */
	optionalHeader() {
		instance.exports.pefileOptionalHeader(this.p);
		return takeResult();
	}

	/** @returns {Result<PeSectionHeader[]>} Parsed section headers. */
	sectionHeaders() {
		instance.exports.pefileSectionHeaders(this.p);
		return takeResult();
	}

	/** @returns {Result<PeHeaders>} Parsed PE headers. */
	headers() {
		instance.exports.pefileHeaders(this.p);
		return takeResult();
	}

	/**
	 * Converts a virtual address to an RVA.
	 *
	 * @overload
	 * @param {number | bigint} va
	 * @param {false} [optional=false]
	 * @returns {Result<number>}
	 */
	/**
	 * Converts a virtual address to an RVA.
	 *
	 * @overload
	 * @param {number | bigint} va
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<number | null>}
	 */
	/**
	 * Converts a virtual address to an RVA.
	 *
	 * @param {number | bigint} va Virtual address.
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<number | null>} The corresponding RVA.
	 */
	vaToRva(va, optional = false) {
		if (optional && (va === 0 || va === 0n)) {
			return null;
		}
		let value = instance.exports.pefileVaToRva(this.p, BigInt(va));
		return takeResult() ?? (value >>> 0);
	}

	/**
	 * Converts an RVA to a virtual address.
	 *
	 * @overload
	 * @param {number} rva
	 * @param {false} [optional=false]
	 * @returns {Result<bigint>}
	 */
	/**
	 * Converts an RVA to a virtual address.
	 *
	 * @overload
	 * @param {number} rva
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<bigint | null>}
	 */
	/**
	 * Converts an RVA to a virtual address.
	 *
	 * @param {number} rva Relative virtual address.
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<bigint | null>} The corresponding virtual address.
	 */
	rvaToVa(rva, optional = false) {
		if (optional && rva === 0) {
			return null;
		}
		let value = instance.exports.pefileRvaToVa(this.p, rva);
		return takeResult() ?? BigInt.asUintN(64, value);
	}

	/**
	 * Converts an RVA to a file offset; zero-filled data returns an Error.
	 *
	 * @overload
	 * @param {number} rva
	 * @param {false} [optional=false]
	 * @returns {Result<number>}
	 */
	/**
	 * Converts an RVA to a file offset; zero-filled data returns an Error.
	 *
	 * @overload
	 * @param {number} rva
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<number | null>}
	 */
	/**
	 * Converts an RVA to a file offset; zero-filled data returns an Error.
	 * @param {number} rva
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<number | null>}
	 */
	rvaToFileOffset(rva, optional = false) {
		if (optional && rva === 0) {
			return null;
		}
		let value = instance.exports.pefileRvaToFileOffset(this.p, rva);
		return takeResult() ?? (value >>> 0);
	}

	/**
	 * Converts a virtual address to a file offset; zero-filled data returns an Error.
	 *
	 * @overload
	 * @param {number | bigint} va
	 * @param {false} [optional=false]
	 * @returns {Result<number>}
	 */
	/**
	 * Converts a virtual address to a file offset; zero-filled data returns an Error.
	 *
	 * @overload
	 * @param {number | bigint} va
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<number | null>}
	 */
	/**
	 * Converts a virtual address to a file offset; zero-filled data returns an Error.
	 * @param {number | bigint} va
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<number | null>}
	 */
	vaToFileOffset(va, optional = false) {
		if (optional && (va === 0 || va === 0n)) {
			return null;
		}
		let value = instance.exports.pefileVaToFileOffset(this.p, BigInt(va));
		return takeResult() ?? (value >>> 0);
	}

	/**
	 * Converts a file offset to an RVA; unmapped raw data returns an Error.
	 *
	 * @overload
	 * @param {number} offset
	 * @param {false} [optional=false]
	 * @returns {Result<number>}
	 */
	/**
	 * Converts a file offset to an RVA; unmapped raw data returns an Error.
	 *
	 * @overload
	 * @param {number} offset
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<number | null>}
	 */
	/**
	 * Converts a file offset to an RVA; unmapped raw data returns an Error.
	 * @param {number} offset
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<number | null>}
	 */
	fileOffsetToRva(offset, optional = false) {
		if (optional && offset === 0) {
			return null;
		}
		let value = instance.exports.pefileFileOffsetToRva(this.p, offset);
		return takeResult() ?? (value >>> 0);
	}

	/**
	 * Converts a file offset to a virtual address; unmapped raw data returns an Error.
	 *
	 * @overload
	 * @param {number} offset
	 * @param {false} [optional=false]
	 * @returns {Result<bigint>}
	 */
	/**
	 * Converts a file offset to a virtual address; unmapped raw data returns an Error.
	 *
	 * @overload
	 * @param {number} offset
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<bigint | null>}
	 */
	/**
	 * Converts a file offset to a virtual address; unmapped raw data returns an Error.
	 * @param {number} offset
	 * @param {boolean} [optional=false] Return null when the input is zero.
	 * @returns {Result<bigint | null>}
	 */
	fileOffsetToVa(offset, optional = false) {
		if (optional && offset === 0) {
			return null;
		}
		let value = instance.exports.pefileFileOffsetToVa(this.p, offset);
		return takeResult() ?? BigInt.asUintN(64, value);
	}

	/**
	 * Disassemble instructions starting in the half-open RVA range [start, end).
	 * With lookback, also includes an instruction overlapping `start`.
	 * Absolute operand symbols require matching base relocations; relative targets
	 * resolve directly. Labels come from exports and import address table entries.
	 *
	 * @param {number} start Start RVA.
	 * @param {number | null} [end=null] End RVA; defaults to one byte after `start`.
	 * @param {DisasmOptions} [options]
	 * @returns {Result<DisassembledInstruction[]>}
	 */
	disasm(start, end = null, options = {}) {
		if (end === null) {
			end = start + 1;
		}
		if (options === null || typeof options !== "object") {
			return new Error("disasm expects an options object");
		}
		let lookback = options.lookback ?? 0;
		if (!Number.isInteger(start) || start < 0 || start > 0xffff_ffff ||
			!Number.isInteger(end) || end < start || end > 0xffff_ffff ||
			!Number.isInteger(lookback) || lookback < 0 || lookback > 0xffff_ffff) {
			return new Error("disasm expects unsigned 32-bit RVAs and lookback");
		}
		instance.exports.pefileDisasm(this.p, start, end, lookback);
		return takeResult();
	}

	/**
	 * Interprets typed data at an RVA using the read type syntax.
	 *
	 * Types include u8/u16/u32/u64, i8/i16/i32/i64, f32/f64, cstr, utf16lez,
	 * pointers (*T), arrays ([T; N] or [T; field]), structs, and unions.
	 * Fields use natural C alignment; pointers use the PE image's bitness.
	 * Null pointers return null; opaque pointers (*unk, *code, *fn) return RVAs.
	 * Reading code, fn, or unk directly returns an error.
	 * Syntax/options errors and failed root reads return Error. Failed nested
	 * reads return inline {$error, $rva} objects alongside successful values.
	 * The u64 and i64 types return bigint. Smaller integers return number.
	 * String previews end with … when truncated and require file-backed bytes.
	 *
	 * @param {number} rva Relative virtual address.
	 * @param {string} type Type expression.
	 * @param {ReadOptions} [options]
	 * @returns {Result<ReadValue>}
	 * @example pefile.read(0x2000, "struct { count: u32, values: *[u16; count] }")
	 */
	read(rva, type, options = {}) {
		if (!Number.isInteger(rva) || rva < 0 || rva > 0xffff_ffff || typeof type !== "string") {
			return new Error("read expects an unsigned 32-bit RVA and a type string");
		}
		using argsWasm = new WasmString(JSON.stringify({ type, options }));
		instance.exports.pefileRead(this.p, rva, argsWasm.address, argsWasm.length);
		return takeResult();
	}

	/**
	 * Copies exactly `bytes` bytes from the virtual image at an RVA.
	 *
	 * Gaps, missing file bytes, and section bytes beyond min(VirtualSize, SizeOfRawData)
	 * are zero-filled. Returns an Error if the range extends beyond SizeOfImage.
	 *
	 * @param {number} rva Relative virtual address.
	 * @param {number} bytes Number of bytes to copy.
	 * @returns {Result<Uint8Array>}
	 */
	hexDumpBytes(rva, bytes) {
		if (!Number.isInteger(rva) || rva < 0 || rva > 0xffff_ffff ||
			!Number.isInteger(bytes) || bytes < 0 || bytes > 0xffff_ffff) {
			return new Error("hexDumpBytes expects an unsigned 32-bit RVA and byte count");
		}
		instance.exports.pefileHexDumpBytes(this.p, rva, bytes);
		return takeResult();
	}

	/**
	 * Returns a packed mask for `bytes` bytes of the virtual image at an RVA.
	 *
	 * Bit i is 1 for a file-backed byte and 0 for zero-fill, even when the on-disk
	 * value is zero. Byte i uses bit (i % 8) of mask byte floor(i / 8), LSB first.
	 * The mask has ceil(bytes / 8) bytes; unused final bits are zero.
	 * Returns an Error if the range extends beyond SizeOfImage.
	 *
	 * @param {number} rva Relative virtual address.
	 * @param {number} bytes Number of virtual image bytes to describe.
	 * @returns {Result<Uint8Array>}
	 */
	hexDumpMask(rva, bytes) {
		if (!Number.isInteger(rva) || rva < 0 || rva > 0xffff_ffff ||
			!Number.isInteger(bytes) || bytes < 0 || bytes > 0xffff_ffff) {
			return new Error("hexDumpMask expects an unsigned 32-bit RVA and byte count");
		}
		instance.exports.pefileHexDumpMask(this.p, rva, bytes);
		return takeResult();
	}

	/**
	 * Returns a view into the PE image starting at an RVA.
	 *
	 * The view borrows WebAssembly memory rather than copying it and may be invalidated if that memory grows.
	 *
	 * @param {number} rva Relative virtual address.
	 * @param {number} [min_size=0] Minimum number of bytes required.
	 * @param {number} [align_of=1] Required alignment.
	 * @returns {Result<Uint8Array>}
	 */
	sliceBytes(rva, min_size = 0, align_of = 1) {
		instance.exports.pefileSliceBytes(this.p, rva, min_size, align_of);
		return takeResult();
	}

	/**
	 * Returns a view into the PE image starting at a virtual address.
	 *
	 * The view borrows WebAssembly memory rather than copying it and may be invalidated if that memory grows.
	 *
	 * @param {number | bigint} va Virtual address.
	 * @param {number} [min_size=0] Minimum number of bytes required.
	 * @param {number} [align_of=1] Required alignment.
	 * @returns {Result<Uint8Array>}
	 */
	readBytes(va, min_size = 0, align_of = 1) {
		instance.exports.pefileReadBytes(this.p, BigInt(va), min_size, align_of);
		return takeResult();
	}

	/** @returns {Result<PeHashes>} File fingerprints. */
	hashes() {
		instance.exports.pefileHashes(this.p);
		return takeResult();
	}

	/** @returns {Result<SectionEntropy[]>} Entropy entries in sectionHeaders() order, including empty/unreadable sections. */
	sectionEntropy() {
		instance.exports.pefileSectionEntropy(this.p);
		return takeResult();
	}


	/** @returns {Result<PeRichStructure | null>} Parsed Rich structure. */
	richStructure() {
		instance.exports.pefileRichStructure(this.p);
		return takeResult();
	}

	/** @returns {Result<PeImportDescriptor[] | null>} Parsed imports. */
	imports() {
		instance.exports.pefileImports(this.p);
		return takeResult();
	}

	/** @returns {Result<PeExportDirectory | null>} Parsed exports. */
	exports() {
		instance.exports.pefileExports(this.p);
		return takeResult();
	}

	/** @returns {Result<PeBaseRelocations | null>} Parsed base relocations. */
	baseRelocations() {
		instance.exports.pefileBaseRelocations(this.p);
		return takeResult();
	}

	/** @returns {Result<PeLoadConfig | null>} Parsed load configuration. */
	loadConfig() {
		instance.exports.pefileLoadConfig(this.p);
		return takeResult();
	}

	/** @returns {Result<PeTls | null>} Parsed TLS directory, or null if absent. */
	tls() {
		instance.exports.pefileTls(this.p);
		return takeResult();
	}

	/** @returns {Result<PeRuntimeFunction[] | null>} Parsed x64 exception directory, or `null` for PE32. */
	exceptionsX64() {
		instance.exports.pefileExceptionsX64(this.p);
		return takeResult();
	}

	/** @returns {Result<string | null>} Embedded PDB file name/path, or null if absent. Malformed debug data or invalid UTF-8 returns an Error. */
	pdbFileName() {
		instance.exports.pefilePdbFileName(this.p);
		return takeResult();
	}

	/** @returns {Result<PeDebugDirectoryEntry[] | null>} Parsed debug directory. */
	debug() {
		instance.exports.pefileDebug(this.p);
		return takeResult();
	}

	/** @returns {Result<PeSecurityDirectory | null>} Certificates in file order, or null if the security directory is absent. */
	security() {
		instance.exports.pefileSecurity(this.p);
		return takeResult();
	}

	/** @returns {Result<PeResourceTreeEntry[] | null>} Parsed resource tree. */
	resourcesTree() {
		instance.exports.pefileResourcesTree(this.p);
		return takeResult();
	}

	/**
	 * Reads resource data by its slash-separated resource path.
	 *
	 * @param {string} path Resource path such as `/#16/#1/#1033`.
	 * @returns {Result<Uint8Array | null>} A copy of the resource bytes, or `null` if not found.
	 */
	resourcesGetResource(path) {
		using nameWasm = new WasmString(path);
		instance.exports.pefileResourcesGetResource(this.p, nameWasm.address, nameWasm.length);
		return takeResult();
	}

	/** @returns {Result<string | null>} The manifest text, or `null` if not found. */
	resourcesManifest() {
		instance.exports.pefileResourcesManifest(this.p);
		return takeResult();
	}

	/** @returns {Result<PeVersionInfo | null>} Parsed version information. */
	resourcesVersionInfo() {
		instance.exports.pefileResourcesVersionInfo(this.p);
		return takeResult();
	}

	/** @returns {Result<Array<ResourceName> | null>} Available icon names, or `null` if absent. */
	resourcesListIcons() {
		instance.exports.pefileListIcons(this.p);
		return takeResult();
	}

	/**
	 * @param {ResourceName} name Icon name or numeric resource ID.
	 * @returns {Result<Uint8Array | null>} A copy of the ICO file, or `null` if not found.
	 */
	resourcesGetIcon(name) {
		using nameWasm = new WasmString(resourceName(name));
		instance.exports.pefileGetIcon(this.p, nameWasm.address, nameWasm.length);
		return takeResult();
	}

	/** @returns {Result<Array<ResourceName> | null>} Available cursor names, or `null` if absent. */
	resourcesListCursors() {
		instance.exports.pefileListCursors(this.p);
		return takeResult();
	}

	/**
	 * @param {ResourceName} name Cursor name or numeric resource ID.
	 * @returns {Result<Uint8Array | null>} A copy of the CUR file, or `null` if not found.
	 */
	resourcesGetCursor(name) {
		using nameWasm = new WasmString(resourceName(name));
		instance.exports.pefileGetCursor(this.p, nameWasm.address, nameWasm.length);
		return takeResult();
	}

	/**
	 * Executes a pattern at exactly one RVA.
	 *
	 * @param {number} rva Relative virtual address.
	 * @param {string} pattern Pattern expression.
	 * @returns {Result<number[] | null>} Captured values, or `null` when the pattern does not match.
	 */
	scannerExec(rva, pattern) {
		using patternWasm = new WasmString(pattern);
		instance.exports.pefileScannerExec(this.p, rva, patternWasm.address, patternWasm.length);
		return takeResult();
	}

	/**
	 * Finds the first pattern match in selected sections.
	 *
	 * @param {string} pattern Pattern expression.
	 * @param {string | number | null} [section] Section name or zero-based section index; omitted selects executable sections.
	 * @returns {Result<ScannerMatch | null>}
	 */
	scannerFind(pattern, section) {
		let argString = JSON.stringify({ pattern, section });
		using argWasm = new WasmString(argString);
		instance.exports.pefileScannerFind(this.p, argWasm.address, argWasm.length);
		return takeResult();
	}

	/**
	 * Finds pattern matches in selected sections.
	 *
	 * @param {string} pattern Pattern expression.
	 * @param {string | number | null} [section] Section name or zero-based section index; omitted selects executable sections.
	 * @param {ScannerMatchOptions} [options]
	 * @returns {Result<ScannerMatch[]>}
	 */
	scannerMatches(pattern, section, options = {}) {
		let argString = JSON.stringify({ pattern, section, ...options });
		using argWasm = new WasmString(argString);
		instance.exports.pefileScannerMatches(this.p, argWasm.address, argWasm.length);
		return takeResult();
	}
}

/**
 * Independently owned factmap layers backed by WebAssembly memory.
 * Dispose the handle when it is no longer needed.
 * Methods return an Error value on failure.
 */
export class Facts {
	/**
	 * Creates an empty collection for the target pointer width.
	 * @param {32 | 64} pointerWidth Pointer width in bits for parsing symbol types.
	 */
	constructor(pointerWidth) {
		/** @private @type {number} */
		this.p = instance.exports.factsNew(pointerWidth);
		if (!this.p) {
			throw takeResult() ?? new Error("Unable to construct Facts");
		}
		takeResult();
	}

	/** Releases the layers from WebAssembly memory. */
	dispose() {
		if (this.p !== 0) {
			instance.exports.factsDrop(this.p);
			this.p = 0;
		}
	}

	/** Releases the layers when used with explicit resource management. */
	[Symbol.dispose]() {
		this.dispose();
	}

	/** @returns {number} Number of stored facts layers; initially zero. */
	getNumLayers() {
		return instance.exports.factsGetNumLayers(this.p) >>> 0;
	}

	/**
	 * Exports a layer as canonical #factmap text, preserving record order and duplicates.
	 * Source whitespace and file comments are discarded; the label is stored separately.
	 * All layer indices are zero-based signed 32-bit integers; negative values count
	 * from the end (-1 is the last layer). Out-of-bounds indices return Error.
	 * @param {number} index
	 * @returns {Result<FactMapText>}
	 */
	getLayer(index) {
		instance.exports.factsGetLayer(this.p, index);
		return takeResult();
	}

	/**
	 * Appends a layer with an empty label and returns its index.
	 * The complete map is validated before appending, using the handle's pointer width.
	 * Parse errors include line numbers.
	 * @param {FactMapText} [facts="#factmap\n"] Complete factmap text.
	 * @returns {Result<number>} New layer index, or Error on failure.
	 */
	addLayer(facts = "#factmap\n") {
		if (typeof facts !== "string") {
			return new Error("Facts must be a string");
		}
		using factsWasm = new WasmString(facts);
		let index = instance.exports.factsAddLayer(this.p, factsWasm.address, factsWasm.length);
		return takeResult() ?? (index >>> 0);
	}

	/**
	 * Deletes a layer. Subsequent indices shift down by one.
	 * @param {number} index Layer index; negative values count from the end.
	 * @returns {Result<null>}
	 */
	deleteLayer(index) {
		instance.exports.factsDeleteLayer(this.p, index);
		return takeResult();
	}

	/**
	 * Appends the source records to the base in order, then removes the source layer.
	 * Keeps the base label and duplicate records. Both indices refer to the original
	 * list; merging a layer into itself succeeds without changing it.
	 * @param {number} base Destination layer index.
	 * @param {number} index Source layer index.
	 * @returns {Result<null>}
	 */
	mergeLayer(base, index) {
		instance.exports.factsMergeLayer(this.p, base, index);
		return takeResult();
	}

	/**
	 * Moves a layer to a final index. Both indices resolve against the original list.
	 * @param {number} index Layer to move.
	 * @param {number} destination Final index; -1 moves to the end.
	 * @returns {Result<null>}
	 */
	shiftLayer(index, destination) {
		instance.exports.factsShiftLayer(this.p, index, destination);
		return takeResult();
	}

	/** @param {number} index Layer index. @returns {Result<string>} The layer's display label. */
	getLayerLabel(index) {
		instance.exports.factsGetLayerLabel(this.p, index);
		return takeResult();
	}

	/** @param {number} index Layer index. @param {string} label Display label. @returns {Result<null>} */
	setLayerLabel(index, label) {
		if (typeof label !== "string") {
			return new Error("Facts label must be a string");
		}
		using labelWasm = new WasmString(label);
		instance.exports.factsSetLayerLabel(this.p, index, labelWasm.address, labelWasm.length);
		return takeResult();
	}

	/**
	 * Validates and appends one fact record using the handle's pointer width.
	 * Errors leave the layer unchanged; duplicates are retained.
	 * @param {number} index Layer index.
	 * @param {FactRecordText} fact Single fact record, such as `Cx1000 "Entry point"`.
	 * @returns {Result<null>}
	 */
	addFact(index, fact) {
		if (typeof fact !== "string") {
			return new Error("Fact must be a string");
		}
		using factWasm = new WasmString(fact);
		instance.exports.factsAddFact(this.p, index, factWasm.address, factWasm.length);
		return takeResult();
	}
}
