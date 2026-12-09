use super::*;
use pelite::{PeFile, PeMemory, image::*};

#[derive(Clone, Copy)]
enum Permissions {
	Symbolic(u32),
	Raw(u32),
}

fn parse_permissions(value: &str) -> std::result::Result<Permissions, String> {
	if let Ok(bits) = value_parser::parse_u32(value) {
		return Ok(Permissions::Raw(bits));
	}
	let invalid = || String::from("expected a combination of r, w, and x or a 32-bit decimal or 0x hex value");
	if value.is_empty() {
		return Err(invalid());
	}
	let mut bits = 0;
	for letter in value.bytes() {
		bits |= match letter {
			b'r' => IMAGE_SCN_MEM_READ,
			b'w' => IMAGE_SCN_MEM_WRITE,
			b'x' => IMAGE_SCN_MEM_EXECUTE,
			_ => return Err(invalid()),
		};
	}
	Ok(Permissions::Symbolic(bits))
}

pub fn command() -> clap::Command {
	clap::Command::new("add-section")
		.about("Append a data section to a PE file")
		.arg(summary::file_arg().required(true))
		.arg(clap::Arg::new("name")
			.value_name("NAME")
			.required(true)
			.help("Section name (up to 8 bytes)"))
		.arg(clap::Arg::new("size")
			.long("size")
			.value_name("N")
			.value_parser(value_parser::parse_u32)
			.required(true)
			.help("Virtual size in bytes (decimal or 0x hex)"))
		.arg(clap::Arg::new("data")
			.long("data")
			.value_name("DATA")
			.value_parser(clap::value_parser!(std::ffi::OsString))
			.help("Payload as base64:<data>, hex:<data>, or a file path"))
		.arg(clap::Arg::new("perms")
			.long("perms")
			.value_name("RWX|N")
			.value_parser(parse_permissions)
			.default_value("r")
			.help("Section permissions using r, w, x, or the full Characteristics value in decimal or 0x hex"))
		.arg(output_arg())
		.after_help("Without --data, the entire section is zero-filled in memory.\n\
			With --data, its file size is the payload length rounded up to FileAlignment.\n\
			A valid input PE checksum is recalculated after the edit.")
}

pub fn run(matches: &clap::ArgMatches) -> Result {
	let path = matches.get_one::<PathBuf>("file").expect("required by clap");
	let name = matches.get_one::<String>("name").expect("required by clap");
	let &size = matches.get_one::<u32>("size").expect("required by clap");
	let &permissions = matches.get_one::<Permissions>("perms").expect("default supplied by clap");
	let data = if let Some(data) = matches.get_one::<std::ffi::OsString>("data") {
		let encoded = data.as_encoded_bytes();
		if let Some(base64) = encoded.strip_prefix(b"base64:") {
			basenc::Base64Std.decode_bytes(base64).map_err(|error| err(format!("invalid base64 data: {error}")))?
		}
		else if let Some(hex) = encoded.strip_prefix(b"hex:") {
			let hex = hex.strip_prefix(b"0x").unwrap_or(hex);
			basenc::LowerHex.decode_bytes(hex).map_err(|error| err(format!("invalid hex data: {error}")))?
		}
		else {
			let path = Path::new(data);
			fs::read(path).file_context("read section data", path)?
		}
	}
	else {
		Vec::new()
	};

	let bytes = PeMemory::open(path).file_context("open", path)?;
	let edited = add_section(bytes, name, size, &data, permissions)?;
	let output = matches.get_one::<PathBuf>("output").unwrap_or(path);
	fs::write(output, &edited).file_context("write", output)?;
	Ok(())
}

fn add_section(mut bytes: PeMemory, name: &str, virtual_size: u32, data: &[u8], permissions: Permissions) -> Result<PeMemory> {
	const HEADER_PAGE: u32 = 0x1000;
	if name.is_empty() || name.len() > IMAGE_SIZEOF_SHORT_NAME || name.as_bytes().contains(&0) {
		return Err(err("section name must be 1 to 8 bytes without NULs"));
	}
	if virtual_size == 0 {
		return Err(err("section virtual size must be greater than zero"));
	}
	if data.len() > virtual_size as usize {
		return Err(err("section data exceeds the requested virtual size"));
	}

	let pe = PeFile::from_bytes(&bytes)?;
	let file_header = pe.file_header();
	if file_header.NumberOfSections >= 96 {
		return Err(err("PE section count is already at the 96-section limit"));
	}
	let section_count = file_header.NumberOfSections + 1;
	let section_count_offset = pe.offset_of(&file_header.NumberOfSections);
	let optional_offset = pe.offset_of(file_header) + mem::size_of::<IMAGE_FILE_HEADER>();
	// These fields share their layout between PE32 and PE32+.
	macro_rules! optional_field {
		($field:ident) => {{
			const OFFSET: usize = mem::offset_of!(IMAGE_OPTIONAL_HEADER32, $field);
			const { assert!(OFFSET == mem::offset_of!(IMAGE_OPTIONAL_HEADER64, $field)) };
			optional_offset + OFFSET
		}};
	}
	let view = bytes.view();
	let file_alignment: u32 = view.read(optional_field!(FileAlignment));
	let section_alignment: u32 = view.read(optional_field!(SectionAlignment));
	if !file_alignment.is_power_of_two() || !section_alignment.is_power_of_two()
		|| section_alignment < file_alignment || (section_alignment < HEADER_PAGE && section_alignment != file_alignment) {
		return Err(err("invalid PE section or file alignment"));
	}
	let input_checksum: u32 = view.read(optional_field!(CheckSum));
	let update_checksum = input_checksum != 0 && input_checksum == pe.headers().check_sum();

	let sections = pe.section_headers().image();
	let section_table = pe.offset_of(sections);
	let section_offset = section_table + mem::size_of_val(sections);
	let section_end = (section_offset + mem::size_of::<IMAGE_SECTION_HEADER>()) as u32;
	let directories = pe.data_directory();
	if pe.offset_of(directories) + mem::size_of_val(directories) > section_table {
		return Err(err("PE data directory overlaps the section table"));
	}

	let mut header_limit = u32::MAX;
	let mut virtual_end: u32 = view.read(optional_field!(SizeOfImage));
	for section in sections {
		header_limit = header_limit.min(section.VirtualAddress);
		if section.SizeOfRawData != 0 {
			header_limit = header_limit.min(section.PointerToRawData);
		}
		let extent = section.VirtualSize.max(section.SizeOfRawData);
		let end = section.VirtualAddress.checked_add(extent).ok_or_else(|| err("existing section RVA range overflows"))?;
		virtual_end = virtual_end.max(end);
	}

	let mut header_size: u32 = view.read(optional_field!(SizeOfHeaders));
	if section_end > header_size {
		let needed = section_end.checked_next_multiple_of(file_alignment)
			.ok_or_else(|| err("section table size overflows"))?;
		let limit = header_limit.min(HEADER_PAGE);
		if needed > limit {
			return Err(err("no room for another section header before the existing sections"));
		}
		header_size = if limit == HEADER_PAGE && HEADER_PAGE.is_multiple_of(file_alignment) {
			HEADER_PAGE
		}
		else {
			needed
		};
	}
	if header_size > header_limit {
		return Err(err("PE headers overlap existing sections"));
	}
	let occupied = bytes.get(section_offset..(section_end as usize).min(bytes.len()))
		.is_some_and(|slot| slot.iter().any(|&byte| byte != 0));
	if occupied || directories.iter().any(|dir| dir.VirtualAddress != 0 && dir.VirtualAddress < section_end
		&& dir.VirtualAddress.saturating_add(dir.Size) > section_offset as u32) {
		return Err(err("the new section header would overwrite existing data"));
	}

	let raw_size = (data.len() as u32).checked_next_multiple_of(file_alignment)
		.ok_or_else(|| err("section raw size overflows"))?;
	let mut virtual_address = virtual_end.max(header_size).checked_next_multiple_of(section_alignment)
		.ok_or_else(|| err("section RVA overflows"))?;
	let mut raw_offset = 0;
	let mut file_size = bytes.len().max(header_size as usize);
	if raw_size != 0 {
		raw_offset = u32::try_from(file_size).ok().and_then(|size| size.checked_next_multiple_of(file_alignment))
			.ok_or_else(|| err("section raw offset overflows"))?;
		if section_alignment < HEADER_PAGE {
			// Low-alignment images require identical RVAs and file offsets.
			virtual_address = virtual_address.max(raw_offset);
			raw_offset = virtual_address;
		}
		file_size = raw_offset.checked_add(raw_size).ok_or_else(|| err("section raw range overflows"))? as usize;
	}
	let image_size = virtual_address.checked_add(virtual_size.max(raw_size))
		.and_then(|end| end.checked_next_multiple_of(section_alignment))
		.ok_or_else(|| err("PE image size overflows"))?;
	let data_kind = if raw_size == 0 { IMAGE_SCN_CNT_UNINITIALIZED_DATA } else { IMAGE_SCN_CNT_INITIALIZED_DATA };
	let characteristics = match permissions {
		Permissions::Symbolic(bits) => bits | data_kind,
		Permissions::Raw(bits) => bits,
	};

	let mut section = IMAGE_SECTION_HEADER {
		Name: [0; IMAGE_SIZEOF_SHORT_NAME],
		VirtualAddress: virtual_address,
		VirtualSize: virtual_size,
		SizeOfRawData: raw_size,
		PointerToRawData: raw_offset,
		PointerToRelocations: 0,
		PointerToLinenumbers: 0,
		NumberOfRelocations: 0,
		NumberOfLinenumbers: 0,
		Characteristics: characteristics,
	};
	section.Name[..name.len()].copy_from_slice(name.as_bytes());

	if file_size > bytes.len() {
		let mut expanded = PeMemory::zeroed(file_size);
		expanded[..bytes.len()].copy_from_slice(&bytes);
		bytes = expanded;
	}
	if raw_size != 0 {
		let start = raw_offset as usize;
		bytes[start..start + data.len()].copy_from_slice(data);
	}
	let view = bytes.view_mut();
	view.write(section_offset, &section);
	view.write(section_count_offset, &section_count);
	view.write(optional_field!(SizeOfHeaders), &header_size);
	view.write(optional_field!(SizeOfImage), &image_size);
	if update_checksum {
		let checksum = PeFile::from_bytes(&bytes)?.headers().check_sum();
		bytes.view_mut().write(optional_field!(CheckSum), &checksum);
	}
	Ok(bytes)
}
