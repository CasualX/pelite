//! Debug directory parsing.

use core::{fmt, iter, mem, ptr, slice, str};

use crate::image;
use crate::util::{AlignTo, CStr};
use crate::{Error, PeLayout, Result};

/// Debug directory.
///
/// # Examples
///
/// ```
/// use pelite::pe64::{Pe, PeFile};
///
/// # #[allow(dead_code)]
/// fn example(file: PeFile<'_>) -> pelite::Result<()> {
/// 	let debug = file.debug()?;
/// 	if let Some(pdb_file_name) = debug.pdb_file_name()? {
/// 		println!("PDB: {}", pdb_file_name);
/// 	}
/// 	Ok(())
/// }
/// ```
#[derive(Copy, Clone)]
pub struct DebugDirectory<'a> {
	data: &'a [u8],
	layout: PeLayout,
	image: &'a [image::IMAGE_DEBUG_DIRECTORY],
}
impl<'a> DebugDirectory<'a> {
	pub(crate) fn new(data: &'a [u8], layout: PeLayout, image: &'a [image::IMAGE_DEBUG_DIRECTORY]) -> Self {
		Self { data, layout, image }
	}
	/// Returns the raw debug directory entries.
	pub fn image(&self) -> &'a [image::IMAGE_DEBUG_DIRECTORY] {
		self.image
	}
	/// Returns the PDB path from the first CodeView entry, if present.
	///
	/// # Errors
	///
	/// * [Bounds][Error::Bounds]: The CodeView data is missing or too short.
	/// * [Misaligned][Error::Misaligned]: The CodeView record is not four-byte aligned.
	/// * [BadMagic][Error::BadMagic]: The CodeView signature is unsupported.
	/// * [Encoding][Error::Encoding]: The PDB path lacks a NUL terminator.
	pub fn pdb_file_name(&self) -> Result<Option<&'a CStr>> {
		for dir in self.iter() {
			if dir.image.Type == image::IMAGE_DEBUG_TYPE_CODEVIEW {
				return Ok(dir.entry()?.and_then(DebugData::as_code_view).map(|cv| cv.pdb_file_name()));
			}
		}
		Ok(None)
	}
	/// Returns an iterator over debug directory entries.
	pub fn iter(&self) -> DebugDirectoryIter<'a> {
		DebugDirectoryIter { data: self.data, layout: self.layout, iter: self.image.iter() }
	}
}
impl<'a> IntoIterator for DebugDirectory<'a> {
	type Item = DebugDirectoryEntry<'a>;
	type IntoIter = DebugDirectoryIter<'a>;
	fn into_iter(self) -> Self::IntoIter {
		self.iter()
	}
}
impl fmt::Debug for DebugDirectory<'_> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		f.debug_struct("DebugDirectory")
			.field("entries", &crate::util::DebugList(self.iter()))
			.finish()
	}
}

/// Iterator over debug directory entries.
#[derive(Clone)]
pub struct DebugDirectoryIter<'a> {
	data: &'a [u8],
	layout: PeLayout,
	iter: slice::Iter<'a, image::IMAGE_DEBUG_DIRECTORY>,
}
impl<'a> DebugDirectoryIter<'a> {
	/// Returns the unconsumed raw debug directory entries.
	pub fn image(&self) -> &'a [image::IMAGE_DEBUG_DIRECTORY] {
		self.iter.as_slice()
	}
	fn make_entry(&self, image: &'a image::IMAGE_DEBUG_DIRECTORY) -> DebugDirectoryEntry<'a> {
		DebugDirectoryEntry { data: debug_data(self.data, self.layout, image), image }
	}
}
impl<'a> Iterator for DebugDirectoryIter<'a> {
	type Item = DebugDirectoryEntry<'a>;
	fn next(&mut self) -> Option<Self::Item> {
		let image = self.iter.next()?;
		Some(self.make_entry(image))
	}
	fn size_hint(&self) -> (usize, Option<usize>) {
		self.iter.size_hint()
	}
	fn count(self) -> usize {
		self.iter.count()
	}
	fn nth(&mut self, n: usize) -> Option<Self::Item> {
		let image = self.iter.nth(n)?;
		Some(DebugDirectoryEntry { data: debug_data(self.data, self.layout, image), image })
	}
}
impl<'a> DoubleEndedIterator for DebugDirectoryIter<'a> {
	fn next_back(&mut self) -> Option<Self::Item> {
		let image = self.iter.next_back()?;
		Some(self.make_entry(image))
	}
}
impl ExactSizeIterator for DebugDirectoryIter<'_> {}
impl iter::FusedIterator for DebugDirectoryIter<'_> {}

/// Entry in a debug directory.
#[derive(Copy, Clone)]
pub struct DebugDirectoryEntry<'a> {
	data: Option<&'a [u8]>,
	image: &'a image::IMAGE_DEBUG_DIRECTORY,
}
impl<'a> DebugDirectoryEntry<'a> {
	/// Returns the raw debug directory entry.
	pub fn image(&self) -> &'a image::IMAGE_DEBUG_DIRECTORY {
		self.image
	}
	/// Returns the raw entry data, if its range is available.
	pub fn data(&self) -> Option<&'a [u8]> {
		self.data
	}
	/// Decodes this debug directory entry.
	///
	/// Returns `Ok(None)` for unsupported debug types.
	///
	/// # Errors
	///
	/// * [Bounds][Error::Bounds]: Data is unavailable or a supported record is truncated.
	/// * [Misaligned][Error::Misaligned]: A CodeView or miscellaneous record is misaligned.
	/// * [BadMagic][Error::BadMagic]: A CodeView or embedded Portable PDB signature is invalid or unsupported.
	/// * [Encoding][Error::Encoding]: A required string is missing a NUL terminator or has invalid encoding.
	/// * [Invalid][Error::Invalid]: A record has an invalid length or field value.
	pub fn entry(&self) -> Result<Option<DebugData<'a>>> {
		match self.image.Type {
			image::IMAGE_DEBUG_TYPE_CODEVIEW => Ok(Some(DebugData::CodeView(code_view(self)?))),
			image::IMAGE_DEBUG_TYPE_FPO => Ok(Some(DebugData::Fpo(Fpo::parse(self.data().ok_or(Error::Bounds)?)?))),
			image::IMAGE_DEBUG_TYPE_MISC => Ok(Some(DebugData::Misc(debug_misc(self)?))),
			image::IMAGE_DEBUG_TYPE_RESERVED10 => Ok(Some(DebugData::Reserved10(Reserved10 { bytes: self.data().ok_or(Error::Bounds)? }))),
			image::IMAGE_DEBUG_TYPE_VC_FEATURE => Ok(Some(DebugData::VcFeature(VcFeature::parse(self.data().ok_or(Error::Bounds)?)?))),
			image::IMAGE_DEBUG_TYPE_POGO => Ok(Some(DebugData::Pgo(Pgo::parse(self.data().ok_or(Error::Bounds)?)?))),
			image::IMAGE_DEBUG_TYPE_ILTCG if self.image.SizeOfData == 0 => Ok(Some(DebugData::Iltcg(Iltcg {}))),
			image::IMAGE_DEBUG_TYPE_REPRO => Ok(Some(DebugData::Repro(repro(self.data().ok_or(Error::Bounds)?)?))),
			image::IMAGE_DEBUG_TYPE_EMBEDDED_PORTABLE_PDB => {
				Ok(Some(DebugData::EmbeddedPortablePdb(EmbeddedPortablePdb::parse(self.data().ok_or(Error::Bounds)?)?)))
			},
			image::IMAGE_DEBUG_TYPE_PDB_CHECKSUM => Ok(Some(DebugData::PdbChecksum(PdbChecksum::parse(self.data().ok_or(Error::Bounds)?)?))),
			image::IMAGE_DEBUG_TYPE_EX_DLLCHARACTERISTICS => {
				let data = self.data().ok_or(Error::Bounds)?;
				let bits = u32::from_le_bytes(*data.first_chunk().ok_or(Error::Bounds)?);
				Ok(Some(DebugData::ExDllChars(ExDllChars(bits))))
			},
			_ => Ok(None),
		}
	}
}

fn debug_data<'a>(data: &'a [u8], layout: PeLayout, image: &image::IMAGE_DEBUG_DIRECTORY) -> Option<&'a [u8]> {
	let size = image.SizeOfData as usize;
	if size == 0 {
		return Some(&data[..0]);
	}
	let offset = match layout {
		PeLayout::File => image.PointerToRawData,
		PeLayout::Section => image.AddressOfRawData,
	} as usize;
	if offset == 0 {
		return None;
	}
	let end = offset.checked_add(size)?;
	data.get(offset..end)
}
impl fmt::Debug for DebugDirectoryEntry<'_> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		f.debug_struct("DebugDirectoryEntry")
			.field("type", &crate::stringify::DebugType(self.image.Type).to_str().ok_or(self.image.Type))
			.field("time_date_stamp", &self.image.TimeDateStamp)
			.field("version", &self.image.Version)
			.field("entry", &self.entry())
			.finish()
	}
}

fn code_view<'a>(dir: &DebugDirectoryEntry<'a>) -> Result<CodeView<'a>> {
	let bytes = dir.data().ok_or(Error::Bounds)?;
	if bytes.len() < 16 {
		return Err(Error::Bounds);
	}
	if !bytes.as_ptr().aligned_to(4) {
		return Err(Error::Misaligned);
	}
	let cv_signature = unsafe { &*(bytes.as_ptr() as *const [u8; 4]) };
	match cv_signature {
		b"NB10" => {
			let image = unsafe { &*(bytes.as_ptr() as *const image::IMAGE_DEBUG_CV_INFO_PDB20) };
			let pdb_file_name = CStr::from_bytes(&bytes[16..]).ok_or(Error::Encoding)?;
			Ok(CodeView::Cv20 { image, pdb_file_name })
		},
		b"RSDS" => {
			if bytes.len() < 24 {
				return Err(Error::Bounds);
			}
			let image = unsafe { &*(bytes.as_ptr() as *const image::IMAGE_DEBUG_CV_INFO_PDB70) };
			let pdb_file_name = CStr::from_bytes(&bytes[24..]).ok_or(Error::Encoding)?;
			Ok(CodeView::Cv70 { image, pdb_file_name })
		},
		_ => Err(Error::BadMagic),
	}
}

fn debug_misc<'a>(dir: &DebugDirectoryEntry<'a>) -> Result<DebugMisc<'a>> {
	let data = dir.data().ok_or(Error::Bounds)?;
	if data.len() < mem::size_of::<image::IMAGE_DEBUG_MISC>() {
		return Err(Error::Bounds);
	}
	if !data.as_ptr().aligned_to(4) {
		return Err(Error::Misaligned);
	}
	let image = unsafe { &*(data.as_ptr() as *const image::IMAGE_DEBUG_MISC) };
	let length = image.Length as usize;
	if length < mem::size_of::<image::IMAGE_DEBUG_MISC>() || length > data.len() {
		return Err(Error::Bounds);
	}
	let name = debug_misc_name(&data[mem::size_of::<image::IMAGE_DEBUG_MISC>()..length], image.Unicode != 0)?;
	Ok(DebugMisc { image, name })
}

fn debug_misc_name(data: &[u8], unicode: bool) -> Result<DebugMiscName<'_>> {
	if !unicode {
		return CStr::from_bytes(data).map(DebugMiscName::Ansi).ok_or(Error::Encoding);
	}
	if data.len() % mem::size_of::<u16>() != 0 {
		return Err(Error::Invalid);
	}
	if !data.as_ptr().aligned_to(mem::align_of::<u16>()) {
		return Err(Error::Misaligned);
	}
	let words = unsafe { slice::from_raw_parts(data.as_ptr() as *const u16, data.len() / mem::size_of::<u16>()) };
	let len = words.iter().position(|&word| word == 0).ok_or(Error::Encoding)?;
	Ok(DebugMiscName::Unicode(&words[..len]))
}

fn repro(data: &[u8]) -> Result<Repro<'_>> {
	if data.is_empty() {
		return Ok(Repro { hash: None });
	}
	let (length, data) = data.split_first_chunk().ok_or(Error::Bounds)?;
	let length = u32::from_le_bytes(*length) as usize;
	let hash = data.get(..length).ok_or(Error::Bounds)?;
	if hash.len() != data.len() {
		return Err(Error::Invalid);
	}
	Ok(Repro { hash: Some(hash) })
}

//----------------------------------------------------------------

/// Decoded contents of a debug directory entry.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(untagged))]
pub enum DebugData<'a> {
	/// CodeView information, usually including a PDB path.
	CodeView(CodeView<'a>),
	/// Frame pointer omission data for x86 functions.
	Fpo(Fpo<'a>),
	/// Miscellaneous debug information.
	Misc(DebugMisc<'a>),
	/// Opaque payload for reserved debug type 10.
	Reserved10(Reserved10<'a>),
	/// Visual C++ feature counters.
	VcFeature(VcFeature),
	/// Profile-guided optimization information.
	Pgo(Pgo<'a>),
	/// Incremental link-time code generation marker.
	Iltcg(Iltcg),
	/// Reproducible-build marker or hash.
	Repro(Repro<'a>),
	/// Embedded Portable PDB metadata and compressed data.
	EmbeddedPortablePdb(EmbeddedPortablePdb<'a>),
	/// Checksum of the associated PDB.
	PdbChecksum(PdbChecksum<'a>),
	/// Extended DLL characteristics.
	ExDllChars(ExDllChars),
}
impl<'a> DebugData<'a> {
	/// Returns the CodeView entry, if this variant contains one.
	pub fn as_code_view(self) -> Option<CodeView<'a>> {
		match self {
			DebugData::CodeView(cv) => Some(cv),
			_ => None,
		}
	}
	/// Returns the frame pointer omission table, if present.
	pub fn as_fpo(self) -> Option<Fpo<'a>> {
		match self {
			DebugData::Fpo(fpo) => Some(fpo),
			_ => None,
		}
	}
	/// Returns the miscellaneous entry, if this variant contains one.
	pub fn as_misc(self) -> Option<DebugMisc<'a>> {
		match self {
			DebugData::Misc(misc) => Some(misc),
			_ => None,
		}
	}
	/// Returns the Visual C++ feature counters, with `GuardN` absent in older records.
	pub fn as_vc_feature(self) -> Option<VcFeature> {
		match self {
			DebugData::VcFeature(feature) => Some(feature),
			_ => None,
		}
	}
	/// Returns the PGO entry, if present.
	pub fn as_pgo(self) -> Option<Pgo<'a>> {
		match self {
			DebugData::Pgo(pgo) => Some(pgo),
			_ => None,
		}
	}
	/// Returns the reproducible-build record, if this variant contains one.
	pub fn as_repro(self) -> Option<Repro<'a>> {
		match self {
			DebugData::Repro(repro) => Some(repro),
			_ => None,
		}
	}
	/// Returns the embedded Portable PDB metadata, if present.
	pub fn as_embedded_portable_pdb(self) -> Option<EmbeddedPortablePdb<'a>> {
		match self {
			DebugData::EmbeddedPortablePdb(pdb) => Some(pdb),
			_ => None,
		}
	}
	/// Returns the PDB checksum, if present.
	pub fn as_pdb_checksum(self) -> Option<PdbChecksum<'a>> {
		match self {
			DebugData::PdbChecksum(checksum) => Some(checksum),
			_ => None,
		}
	}
	/// Returns the extended DLL characteristics, if this variant contains them.
	pub fn as_ex_dll_chars(self) -> Option<ExDllChars> {
		match self {
			DebugData::ExDllChars(characteristics) => Some(characteristics),
			_ => None,
		}
	}
}

//----------------------------------------------------------------

/// CodeView information.
#[derive(Copy, Clone)]
pub enum CodeView<'a> {
	/// CodeView 2.0 debug information.
	Cv20 {
		/// Underlying CodeView 2.0 record.
		image: &'a image::IMAGE_DEBUG_CV_INFO_PDB20,
		/// Nul-terminated PDB path following the record.
		pdb_file_name: &'a CStr,
	},
	/// CodeView 7.0 debug information.
	Cv70 {
		/// Underlying CodeView 7.0 record.
		image: &'a image::IMAGE_DEBUG_CV_INFO_PDB70,
		/// Nul-terminated PDB path following the record.
		pdb_file_name: &'a CStr,
	},
}
impl<'a> CodeView<'a> {
	/// Returns the four-byte CodeView format signature as a string.
	pub fn format(&self) -> &'a str {
		let cv_signature = match self {
			CodeView::Cv20 { image, .. } => &image.CvSignature,
			CodeView::Cv70 { image, .. } => &image.CvSignature,
		} as *const _ as *const [u8; 4];
		unsafe { str::from_utf8_unchecked(&*cv_signature) }
	}
	/// Returns the PDB age used to match the image with its symbols.
	pub fn age(&self) -> u32 {
		match self {
			CodeView::Cv20 { image, .. } => image.Age,
			CodeView::Cv70 { image, .. } => image.Age,
		}
	}
	/// Returns the recorded PDB path.
	pub fn pdb_file_name(&self) -> &'a CStr {
		match self {
			CodeView::Cv20 { pdb_file_name, .. } => pdb_file_name,
			CodeView::Cv70 { pdb_file_name, .. } => pdb_file_name,
		}
	}
}
impl<'a> fmt::Debug for CodeView<'a> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		let mut stru = f.debug_struct("CodeView");
		stru.field("format", &self.format());
		stru.field("pdb_file_name", &self.pdb_file_name());
		match self {
			CodeView::Cv20 { image, .. } => {
				stru.field("time_date_stamp", &image.TimeDateStamp);
				stru.field("age", &image.Age);
			},
			CodeView::Cv70 { image, .. } => {
				stru.field("signature", &image.Signature);
				stru.field("age", &image.Age);
			},
		}
		stru.finish()
	}
}

//----------------------------------------------------------------

/// Miscellaneous debug information.
#[derive(Copy, Clone)]
pub struct DebugMisc<'a> {
	pub(crate) image: &'a image::IMAGE_DEBUG_MISC,
	pub(crate) name: DebugMiscName<'a>,
}
impl<'a> DebugMisc<'a> {
	/// Returns the raw miscellaneous debug header.
	pub fn image(&self) -> &'a image::IMAGE_DEBUG_MISC {
		self.image
	}
	/// Returns the separate debug file name.
	pub fn name(&self) -> DebugMiscName<'a> {
		self.name
	}
}
impl<'a> fmt::Debug for DebugMisc<'a> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		f.debug_struct("DebugMisc")
			.field("data_type", &self.image.DataType)
			.field("length", &self.image.Length)
			.field("unicode", &self.image.Unicode)
			.field("name", &self.name)
			.finish()
	}
}

/// Name stored in an [`IMAGE_DEBUG_MISC`][image::IMAGE_DEBUG_MISC] record.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(untagged))]
pub enum DebugMiscName<'a> {
	/// Nul-terminated byte string.
	Ansi(&'a CStr),
	/// Nul-terminated UTF-16 string, without the terminator.
	Unicode(&'a [u16]),
}

//----------------------------------------------------------------

/// Table of frame pointer omission records for x86 functions.
#[derive(Copy, Clone)]
pub struct Fpo<'a> {
	bytes: &'a [u8],
}
impl<'a> Fpo<'a> {
	fn parse(bytes: &'a [u8]) -> Result<Self> {
		if bytes.len() % mem::size_of::<image::FPO_DATA>() != 0 {
			return Err(Error::Bounds);
		}
		Ok(Self { bytes })
	}
	/// Returns the records in table order.
	pub fn iter(&self) -> impl ExactSizeIterator<Item = image::FPO_DATA> + Clone + 'a {
		self.bytes.chunks_exact(mem::size_of::<image::FPO_DATA>()).map(|record| {
			// SAFETY: Each chunk is a full record and every bit pattern is valid.
			unsafe { ptr::read_unaligned(record.as_ptr().cast::<image::FPO_DATA>()) }
		})
	}
}
impl fmt::Debug for Fpo<'_> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		f.debug_struct("Fpo")
			.field("functions", &crate::util::DebugList(self.iter()))
			.finish()
	}
}

/// Opaque payload for reserved debug type 10.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Reserved10<'a> {
	#[cfg_attr(feature = "serde", serde(rename = "data"))]
	bytes: &'a [u8],
}
impl<'a> Reserved10<'a> {
	/// Returns the payload exactly as stored in the image.
	pub fn bytes(&self) -> &'a [u8] {
		self.bytes
	}
}

/// Visual C++ feature counters, including any optional fields present in the record.
#[allow(non_snake_case)]
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct VcFeature {
	/// Objects compiled with a compiler older than Visual C++ 11.
	pub PreVCPP: u32,
	/// C and C++ objects.
	pub CCPP: u32,
	/// Objects using buffer security checks.
	pub GS: u32,
	/// Objects using SDL checks.
	pub SDL: u32,
	/// GuardN counter, if it is present.
	pub GuardN: Option<u32>,
}
impl VcFeature {
	fn parse(data: &[u8]) -> Result<Self> {
		let (counters, tail) = data.split_first_chunk::<16>().ok_or(Error::Bounds)?;
		let guard_n = if tail.is_empty() {
			None
		}
		else {
			Some(u32::from_le_bytes(*tail.first_chunk().ok_or(Error::Bounds)?))
		};
		let (counters, _) = counters.as_chunks::<4>();
		Ok(Self {
			PreVCPP: u32::from_le_bytes(counters[0]),
			CCPP: u32::from_le_bytes(counters[1]),
			GS: u32::from_le_bytes(counters[2]),
			SDL: u32::from_le_bytes(counters[3]),
			GuardN: guard_n,
		})
	}
}

/// Profile-guided optimization information.
#[derive(Copy, Clone)]
pub struct Pgo<'a> {
	bytes: &'a [u8],
}
impl<'a> Pgo<'a> {
	fn parse(bytes: &'a [u8]) -> Result<Self> {
		if bytes.len() < 4 {
			return Err(Error::Bounds);
		}
		if bytes.len() % 4 != 0 {
			return Err(Error::Invalid);
		}
		let pgo = Self { bytes };
		for item in pgo.iter() {
			item?;
		}
		Ok(pgo)
	}
	/// Returns the raw PGO record bytes.
	pub fn bytes(&self) -> &'a [u8] {
		self.bytes
	}
	/// Returns the PGO format signature.
	pub fn signature(&self) -> PgoSignature {
		PgoSignature::from(u32::from_le_bytes(*self.bytes.first_chunk().unwrap()))
	}
	/// Returns an iterator over PGO sections.
	pub fn iter(&self) -> PgoIter<'a> {
		PgoIter { bytes: &self.bytes[4..] }
	}
}
impl<'a> IntoIterator for Pgo<'a> {
	type Item = Result<PgoItem<'a>>;
	type IntoIter = PgoIter<'a>;
	fn into_iter(self) -> PgoIter<'a> {
		self.iter()
	}
}
impl fmt::Debug for Pgo<'_> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		f.debug_struct("Pgo")
			.field("signature", &self.signature())
			.field("sections", &crate::util::DebugList(self.iter()))
			.finish()
	}
}

/// Four-byte format signature at the start of a PGO debug record.
///
/// The bytes use the conventional spelling displayed by Microsoft tools. The
/// PE stores the signature as a little-endian integer, so [`PgoSignature::LTCG`][PgoSignature::LTCG]
/// corresponds to the on-disk bytes `GCTL`.
#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq)]
#[repr(transparent)]
pub struct PgoSignature(pub [u8; 4]);
impl PgoSignature {
	/// PGO data without a format signature.
	pub const ZERO: Self = Self([0; 4]);
	/// Link-time code generation data.
	pub const LTCG: Self = Self(*b"LTCG");
	/// Profile-guided instrumentation data.
	pub const PGI: Self = Self(*b"PGI\0");
	/// Profile-guided optimization data.
	pub const PGO: Self = Self(*b"PGO\0");
	/// Profile-guided optimization-use data.
	pub const PGU: Self = Self(*b"PGU\0");
	/// Static profile-guided optimization data.
	pub const SPGO: Self = Self(*b"SPGO");

	/// Returns the signature bytes in conventional order.
	pub fn as_bytes(&self) -> &[u8; 4] {
		&self.0
	}
	/// Returns the signature bytes in conventional order.
	pub fn into_bytes(self) -> [u8; 4] {
		self.0
	}
	/// Returns the integer signature stored in the record.
	pub fn raw(self) -> u32 {
		u32::from_be_bytes(self.0)
	}
}
impl fmt::Display for PgoSignature {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		let end = self.0.iter().rposition(|&byte| byte != 0).map_or(0, |index| index + 1);
		for &byte in &self.0[..end] {
			match byte {
				b'\\' => f.write_str("\\\\")?,
				0x20..=0x7e => fmt::Write::write_char(f, byte as char)?,
				_ => write!(f, "\\x{byte:02X}")?,
			}
		}
		Ok(())
	}
}
impl From<u32> for PgoSignature {
	fn from(raw: u32) -> Self {
		Self(raw.to_be_bytes())
	}
}
impl From<[u8; 4]> for PgoSignature {
	fn from(bytes: [u8; 4]) -> Self {
		Self(bytes)
	}
}

/// Iterator over PGO sections.
#[derive(Clone)]
pub struct PgoIter<'a> {
	bytes: &'a [u8],
}
impl<'a> Iterator for PgoIter<'a> {
	type Item = Result<PgoItem<'a>>;
	fn next(&mut self) -> Option<Self::Item> {
		if self.bytes.is_empty() {
			return None;
		}
		if self.bytes.len() < 12 {
			self.bytes = &[];
			return Some(Err(Error::Bounds));
		}
		let (rva, bytes) = self.bytes.split_first_chunk().unwrap();
		let (size, bytes) = bytes.split_first_chunk().unwrap();
		let Some(name) = CStr::from_bytes(bytes) else {
			self.bytes = &[];
			return Some(Err(Error::Encoding));
		};
		self.bytes = &bytes[name.c_str().len().next_multiple_of(4)..];
		Some(Ok(PgoItem { rva: u32::from_le_bytes(*rva), size: u32::from_le_bytes(*size), name }))
	}
}
impl<'a> core::iter::FusedIterator for PgoIter<'a> {}

/// Describes a PGO section.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PgoItem<'a> {
	/// Relative virtual address of the section.
	pub rva: u32,
	/// Size of the section in bytes.
	pub size: u32,
	/// Nul-terminated section name.
	pub name: &'a CStr,
}

/// Empty incremental link-time code generation marker.
#[derive(Copy, Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Iltcg {}

/// A reproducible-build marker with an optional embedded hash.
#[derive(Copy, Clone, Debug)]
pub struct Repro<'a> {
	hash: Option<&'a [u8]>,
}
impl<'a> Repro<'a> {
	/// Returns the embedded hash bytes, if present.
	pub fn hash(&self) -> Option<&'a [u8]> {
		self.hash
	}
}

/// Embedded Portable PDB header and raw Deflate payload.
#[derive(Copy, Clone)]
pub struct EmbeddedPortablePdb<'a> {
	uncompressed_size: u32,
	compressed_data: &'a [u8],
}
impl<'a> EmbeddedPortablePdb<'a> {
	fn parse(bytes: &'a [u8]) -> Result<Self> {
		let (signature, bytes) = bytes.split_first_chunk().ok_or(Error::Bounds)?;
		if signature != b"MPDB" {
			return Err(Error::BadMagic);
		}
		let (size, compressed_data) = bytes.split_first_chunk().ok_or(Error::Bounds)?;
		if compressed_data.is_empty() {
			return Err(Error::Bounds);
		}
		let uncompressed_size = u32::from_le_bytes(*size);
		if uncompressed_size == 0 || uncompressed_size > i32::MAX as u32 {
			return Err(Error::Invalid);
		}
		Ok(Self { uncompressed_size, compressed_data })
	}
	/// Returns the uncompressed size declared by the record.
	pub fn uncompressed_size(&self) -> u32 {
		self.uncompressed_size
	}
	/// Returns the size of the raw Deflate stream.
	pub fn compressed_size(&self) -> u32 {
		// The stream is part of an entry whose size is stored as a u32.
		self.compressed_data.len() as u32
	}
	/// Returns the raw Deflate stream.
	pub fn compressed_data(&self) -> &'a [u8] {
		self.compressed_data
	}
}
impl fmt::Debug for EmbeddedPortablePdb<'_> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		f.debug_struct("EmbeddedPortablePdb")
			.field("uncompressed_size", &self.uncompressed_size)
			.field("compressed_size", &self.compressed_size())
			.finish()
	}
}

/// Checksum of the PDB associated with the image.
#[derive(Copy, Clone, Debug)]
pub struct PdbChecksum<'a> {
	algorithm: &'a str,
	checksum: &'a [u8],
}
impl<'a> PdbChecksum<'a> {
	fn parse(bytes: &'a [u8]) -> Result<Self> {
		let name = CStr::from_bytes(bytes).ok_or(Error::Encoding)?;
		let algorithm = name.to_str()?;
		let checksum = &bytes[name.c_str().len()..];
		let expected_length = match algorithm {
			"SHA1" => 20,
			"SHA256" => 32,
			"SHA384" => 48,
			"SHA512" => 64,
			_ => checksum.len(),
		};
		if algorithm.is_empty() || checksum.is_empty() || checksum.len() != expected_length {
			return Err(Error::Invalid);
		}
		Ok(Self { algorithm, checksum })
	}
	/// Returns the case-sensitive algorithm name.
	pub fn algorithm(&self) -> &'a str {
		self.algorithm
	}
	/// Returns the checksum bytes.
	pub fn checksum(&self) -> &'a [u8] {
		self.checksum
	}
}

/// Extended DLL characteristics stored in a debug directory entry.
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ExDllChars(u32);
impl ExDllChars {
	/// Returns the complete bitmask, including bits without a known name.
	pub fn bits(self) -> u32 {
		self.0
	}
	/// Iterates over the names of the set `IMAGE_DLLCHARACTERISTICS_EX_*` flags.
	pub fn flags(self) -> impl Clone + Iterator<Item = &'static str> {
		crate::stringify::ExDllChars(self.0).to_strs()
	}
}
impl fmt::Debug for ExDllChars {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		f.debug_struct("ExDllChars")
			.field("bits", &self.bits())
			.field("flags", &crate::util::DebugList(self.flags()))
			.finish()
	}
}

//----------------------------------------------------------------

serde_impl! {
	impl Serialize for DebugDirectory<'_> {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			serializer.collect_seq(self.into_iter())
		}
	}
	impl Serialize for DebugDirectoryEntry<'_> {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			let is_human_readable = serializer.is_human_readable();
			let mut state = serializer.serialize_struct("DebugDirectoryEntry", 3)?;
			state.serialize_field("image", self.image)?;
			if is_human_readable {
				state.serialize_field("type", &crate::stringify::DebugType(self.image.Type).to_str())?;
			}
			else {
				state.serialize_field("type", &self.image.Type)?;
			}
			match self.entry() {
				Err(error) if is_human_readable => {
					#[derive(serde::Serialize)]
					struct EntryError {
						#[serde(rename = "$error")]
						error: &'static str,
					}
					state.serialize_field("entry", &EntryError { error: error.to_str() })?;
				},
				entry => state.serialize_field("entry", &entry.ok().flatten())?,
			}
			state.end()
		}
	}

	impl Serialize for PgoSignature {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			if serializer.is_human_readable() {
				serializer.collect_str(self)
			}
			else {
				serializer.serialize_bytes(&self.0)
			}
		}
	}

	impl<'a> Serialize for CodeView<'a> {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			let mut state = serializer.serialize_struct("CodeView", 3)?;
			match self {
				CodeView::Cv20 { image, .. } => state.serialize_field("image", image)?,
				CodeView::Cv70 { image, .. } => state.serialize_field("image", image)?,
			}
			state.serialize_field("format", &self.format())?;
			state.serialize_field("pdb_file_name", &self.pdb_file_name())?;
			state.end()
		}
	}
	impl<'a> Serialize for DebugMisc<'a> {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			let mut state = serializer.serialize_struct("DebugMisc", 2)?;
			state.serialize_field("image", self.image)?;
			state.serialize_field("name", &self.name)?;
			state.end()
		}
	}
	impl Serialize for Fpo<'_> {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			let mut state = serializer.serialize_struct("Fpo", 1)?;
			state.serialize_field("functions", &SerdeIter(self.iter()))?;
			state.end()
		}
	}
	impl Serialize for Pgo<'_> {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			let mut state = serializer.serialize_struct("Pgo", 2)?;
			state.serialize_field("signature", &self.signature())?;
			state.serialize_field("sections", &SerdeIter(self.iter()))?;
			state.end()
		}
	}
	impl Serialize for Repro<'_> {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			let is_human_readable = serializer.is_human_readable();
			let mut state = serializer.serialize_struct("Repro", 1)?;
			if is_human_readable {
				state.serialize_field("hash", &self.hash.map(|hash| basenc::LowerHex.encode(hash)))?;
			}
			else {
				state.serialize_field("hash", &self.hash)?;
			}
			state.end()
		}
	}
	impl Serialize for EmbeddedPortablePdb<'_> {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			let mut state = serializer.serialize_struct("EmbeddedPortablePdb", 2)?;
			state.serialize_field("uncompressed_size", &self.uncompressed_size)?;
			state.serialize_field("compressed_size", &self.compressed_size())?;
			state.end()
		}
	}
	impl Serialize for PdbChecksum<'_> {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			let is_human_readable = serializer.is_human_readable();
			let mut state = serializer.serialize_struct("PdbChecksum", 2)?;
			state.serialize_field("algorithm", self.algorithm)?;
			if is_human_readable {
				state.serialize_field("checksum", &basenc::LowerHex.encode(self.checksum))?;
			}
			else {
				state.serialize_field("checksum", &self.checksum)?;
			}
			state.end()
		}
	}
	impl Serialize for ExDllChars {
		fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
			if !serializer.is_human_readable() {
				return serializer.serialize_u32(self.bits());
			}
			let mut state = serializer.serialize_struct("ExDllChars", 2)?;
			state.serialize_field("bits", &self.bits())?;
			state.serialize_field("flags", &SerdeIter(self.flags()))?;
			state.end()
		}
	}
}
